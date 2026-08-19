use async_graphql::{EmptySubscription, Object, Schema, SimpleObject, Enum, InputObject};
use async_graphql_axum::{GraphQLRequest, GraphQLResponse};
use axum::{
    extract::State,
    response::{Html, IntoResponse},
    routing::{get, post},
    Router,
};
use std::sync::{Arc, RwLock};
use tower_http::cors::{Any, CorsLayer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Enum)]
enum Published {
    Yes,
    No,
}

#[derive(Debug, Clone, SimpleObject)]
struct Course {
    id: i32,
    title: String,
    published: Published,
    price: f32,
}

impl Course {
    fn new(id: i32, title: &str, published: Published, price: f32) -> Self {
        Self {
            id,
            title: title.to_string(),
            published,
            price,
        }
    }
}

#[derive(Clone)]
struct CourseRepository {
    courses: Arc<RwLock<Vec<Course>>>,
}

#[derive(InputObject)]
struct PriceRangeInput {
    min: Option<f32>,
    max: Option<f32>,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
enum SortStrategy {
    IdAsc,
    IdDesc,
    TitleAsc,
    TitleDesc,
    PriceAsc,
    PriceDesc,
}

#[derive(InputObject)]
struct CreateCourseInput {
    id: i32,
    title: String,
    published: Published,
    price: f32,
}

#[derive(InputObject)]
struct UpdateCourseInput {
    title: Option<String>,
    published: Option<Published>,
    price: Option<f32>,
}

struct QueryRoot;

#[Object]
impl QueryRoot {
    async fn courses(
        &self,
        ctx: &async_graphql::Context<'_>,
        ids: Option<Vec<i32>>,
        title: Option<String>,
        published: Option<Published>,
        price_range: Option<PriceRangeInput>,
        sort: Option<SortStrategy>,
    ) -> async_graphql::Result<Vec<Course>> {
        let repo = ctx.data::<CourseRepository>()
            .map_err(|_| async_graphql::Error::new("Repository context missing!"))?;
        
        let db = repo.courses.read().map_err(|_| async_graphql::Error::new("Database Lock Poisoned!"))?;
        
        let mut results: Vec<Course> = db
            .iter()
            .filter(|course| {
                let matches_id = ids.as_ref().map_or(true, |id_list| id_list.contains(&course.id));
                let matches_published = published.map_or(true, |p| course.published == p);
                let matches_title = title.as_deref().map_or(true, |term| {
                    course.title.to_lowercase().contains(&term.to_lowercase())
                });
                let matches_price = price_range.as_ref().map_or(true, |range| {
                    let min_ok = range.min.map_or(true, |min_val| course.price >= min_val);
                    let max_ok = range.max.map_or(true, |max_val| course.price <= max_val);
                    min_ok && max_ok
                });

                matches_id && matches_published && matches_title && matches_price
            })
            .cloned()
            .collect();

        match sort.unwrap_or(SortStrategy::IdAsc) {
            SortStrategy::IdAsc => results.sort_by_key(|c| c.id),
            SortStrategy::IdDesc => results.sort_by_key(|c| std::cmp::Reverse(c.id)),
            SortStrategy::TitleAsc => results.sort_by(|a, b| a.title.cmp(&b.title)),
            SortStrategy::TitleDesc => results.sort_by(|a, b| b.title.cmp(&a.title)),
            SortStrategy::PriceAsc => results.sort_by(|a, b| a.price.partial_cmp(&b.price).unwrap_or(std::cmp::Ordering::Equal)),
            SortStrategy::PriceDesc => results.sort_by(|a, b| b.price.partial_cmp(&a.price).unwrap_or(std::cmp::Ordering::Equal)),
        }

        Ok(results)
    }
}

struct MutationRoot;

#[Object]
impl MutationRoot {
    async fn create_course(
        &self,
        ctx: &async_graphql::Context<'_>,
        input: CreateCourseInput,
    ) -> async_graphql::Result<Course> {
        let repo = ctx.data::<CourseRepository>()
            .map_err(|_| async_graphql::Error::new("Repository context missing!"))?;
        
        let mut db = repo.courses.write().map_err(|_| async_graphql::Error::new("Database Lock Poisoned!"))?;
        
        if db.iter().any(|existing| existing.id == input.id) {
            return Err(async_graphql::Error::new(format!("Validation Error: Course with ID {} already exists!", input.id)));
        }

        let new_course = Course::new(input.id, &input.title, input.published, input.price);

        db.push(new_course.clone());
        Ok(new_course)
    }

    async fn update_course(
        &self,
        ctx: &async_graphql::Context<'_>,
        id: i32,
        input: UpdateCourseInput,
    ) -> async_graphql::Result<Course> {
        let repo = ctx.data::<CourseRepository>()
            .map_err(|_| async_graphql::Error::new("Repository context missing!"))?;
        
        let mut db = repo.courses.write().map_err(|_| async_graphql::Error::new("Database Lock Poisoned!"))?;
        
        let course = db.iter_mut()
            .find(|c| c.id == id)
            .ok_or_else(|| async_graphql::Error::new(format!("Not Found Error: Course with ID {} does not exist!", id)))?;

        if let Some(new_title) = input.title {
            course.title = new_title;
        }
        if let Some(new_status) = input.published {
            course.published = new_status;
        }
        if let Some(new_price) = input.price {
            course.price = new_price;
        }

        Ok(course.clone())
    }

    async fn delete_course(
        &self,
        ctx: &async_graphql::Context<'_>,
        id: i32,
    ) -> async_graphql::Result<bool> {
        let repo = ctx.data::<CourseRepository>()
            .map_err(|_| async_graphql::Error::new("Repository context missing!"))?;
        
        let mut db = repo.courses.write().map_err(|_| async_graphql::Error::new("Database Lock Poisoned!"))?;
        let original_len = db.len();
        
        db.retain(|course| course.id != id);
        
        if db.len() == original_len {
            return Err(async_graphql::Error::new(format!("Not Found Error: Course with ID {} does not exist!", id)));
        }

        Ok(true)
    }
}

type CourseSchema = Schema<QueryRoot, MutationRoot, EmptySubscription>;

async fn graphiql() -> impl IntoResponse {
    Html(async_graphql::http::GraphiQLSource::build().endpoint("/api/v1/graphql").finish())
}

async fn graphql_handler(
    State(schema): State<CourseSchema>,
    req: GraphQLRequest,
) -> GraphQLResponse {
    schema.execute(req.into_inner()).await.into()
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let initial_courses = vec![
        Course::new(1, "Title 1", Published::Yes, 25.0),
        Course::new(2, "Title 2", Published::No, 10.0),
        Course::new(3, "Product 3", Published::Yes, 45.5),
        Course::new(4, "Title 4", Published::Yes, 9.99),
        Course::new(5, "Product 5", Published::No, 120.0),
        Course::new(6, "Product 6", Published::Yes, 75.0),
    ];

    let repo = CourseRepository {
        courses: Arc::new(RwLock::new(initial_courses)),
    };

    let schema = Schema::build(QueryRoot, MutationRoot, EmptySubscription)
        .data(repo) 
        .finish();

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/graphql", post(graphql_handler))
        .route("/graphiql", get(graphiql))
        .with_state(schema)
        .layer(cors);

    let api_routes = Router::new()
        .nest("/api/v1", app)
        .fallback(|| async { (axum::http::StatusCode::NOT_FOUND, "Route Not Found") });

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("GraphQL Playground UI active on: http://localhost:3000/api/v1/graphiql");
    
    axum::serve(listener, api_routes).await?;
    Ok(())
}