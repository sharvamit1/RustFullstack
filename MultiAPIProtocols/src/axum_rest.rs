use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, put},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, RwLock};
use tower_http::cors::{Any, CorsLayer};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Course {
    id: i8,
    title: String,
    published: Published,
    price: f32,
}

#[derive(Debug, PartialEq, Clone, Copy, Serialize, Deserialize)]
enum Published {
    Yes,
    No,
}

impl Course {
    fn new(id: i8, title: &str, published: Published, price: f32) -> Self {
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

#[derive(Debug, Clone, Copy, Deserialize)]
enum SortStrategy {
    #[serde(rename = "id_asc")]
    IdAsc,
    #[serde(rename = "id_desc")]
    IdDesc,
    #[serde(rename = "title_asc")]
    TitleAsc,
    #[serde(rename = "title_desc")]
    TitleDesc,
    #[serde(rename = "price_asc")]
    PriceAsc,
    #[serde(rename = "price_desc")]
    PriceDesc,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
struct PriceRange {
    min: Option<f32>,
    max: Option<f32>,
}

#[derive(Debug, Clone, Deserialize)]
struct FilterCoursesQuery {
    ids: Option<String>,
    title: Option<String>,
    published: Option<Published>,
    min_price: Option<f32>,
    max_price: Option<f32>,
    sort: Option<SortStrategy>,
}

struct FilterCourses {
    ids: Option<Vec<i8>>,
    title: Option<String>,
    published: Option<Published>,
    price_range: Option<PriceRange>,
    sort: Option<SortStrategy>,
}

#[derive(Debug, Clone, Deserialize)]
struct UpdateCourseInput {
    title: Option<String>,
    published: Option<Published>,
    price: Option<f32>,
}

#[derive(Debug, Clone, Deserialize)]
struct CreateCourseInput {
    id: i8,
    title: String,
    published: Published,
    price: f32,
}

impl CourseRepository {
    fn new(data: Vec<Course>) -> Self {
        Self {
            courses: Arc::new(RwLock::new(data)),
        }
    }

    async fn fetch_courses(&self, filtered: FilterCourses) -> Result<Vec<Course>, String> {
        let db = self.courses.read().map_err(|_| "Database Lock Poisoned!".to_string())?;
        
        let mut results: Vec<Course> = db
            .iter()
            .filter(|course| {
                let matches_id = filtered.ids.as_ref()
                    .map_or(true, |id_list| id_list.contains(&course.id));
                
                let matches_published = filtered.published
                    .map_or(true, |p| course.published == p);
                
                let matches_title = filtered.title.as_deref()
                    .map_or(true, |term| course.title.to_lowercase().contains(&term.to_lowercase()));
                
                let matches_price = filtered.price_range.map_or(true, |range| {
                    let min_ok = range.min.map_or(true, |min_val| course.price >= min_val);
                    let max_ok = range.max.map_or(true, |max_val| course.price <= max_val);
                    min_ok && max_ok
                });

                matches_id && matches_published && matches_title && matches_price
            })
            .cloned()
            .collect();

        match filtered.sort.unwrap_or(SortStrategy::IdAsc) {
            SortStrategy::IdAsc => results.sort_by_key(|c| c.id),
            SortStrategy::IdDesc => results.sort_by_key(|c| std::cmp::Reverse(c.id)),
            SortStrategy::TitleAsc => results.sort_by(|a, b| a.title.cmp(&b.title)),
            SortStrategy::TitleDesc => results.sort_by(|a, b| b.title.cmp(&a.title)),
            SortStrategy::PriceAsc => results.sort_by(|a, b| a.price.partial_cmp(&b.price).unwrap_or(std::cmp::Ordering::Equal)),
            SortStrategy::PriceDesc => results.sort_by(|a, b| b.price.partial_cmp(&a.price).unwrap_or(std::cmp::Ordering::Equal)),
        }

        Ok(results)
    }

    async fn update_course(&self, id: i8, updates: UpdateCourseInput) -> Result<(), String> {
        let mut db = self.courses.write().map_err(|_| "Database Lock Poisoned!".to_string())?;
        let course = db.iter_mut()
            .find(|course| course.id == id)
            .ok_or_else(|| format!("Course with ID {} does not exist!", id))?;

        if let Some(new_title) = updates.title {
            course.title = new_title;
        }
        if let Some(new_status) = updates.published {
            course.published = new_status;
        }
        if let Some(new_price) = updates.price {
            course.price = new_price;
        }
        Ok(())
    }

    async fn add_course(&self, course: Course) -> Result<(), String> {
        let mut db = self.courses.write().map_err(|_| "Database Lock Poisoned!".to_string())?;
        if db.iter().any(|existing| existing.id == course.id) {
            return Err(format!("Course with ID {} already exists!", course.id));
        }
        db.push(course);
        Ok(())
    }

    async fn delete_course(&self, id: i8) -> Result<(), String> {
        let mut db = self.courses.write().map_err(|_| "Database Lock Poisoned!".to_string())?;
        let original_len = db.len();
        db.retain(|course| course.id != id);
        if db.len() == original_len {
            return Err(format!("Course with ID {} does not exist!", id));
        }
        Ok(())
    }
}

async fn list_courses_handler(
    State(repo): State<CourseRepository>,
    Query(query): Query<FilterCoursesQuery>,
) -> impl IntoResponse {
    let parsed_ids = query.ids.map(|id_str| {
        id_str
            .split(',')
            .filter_map(|s| s.trim().parse::<i8>().ok())
            .collect::<Vec<i8>>()
    });

    let price_range = if query.min_price.is_some() || query.max_price.is_some() {
        Some(PriceRange {
            min: query.min_price,
            max: query.max_price,
        })
    } else {
        None
    };

    let filter = FilterCourses {
        ids: parsed_ids,
        title: query.title,
        published: query.published,
        price_range,
        sort: query.sort,
    };

    match repo.fetch_courses(filter).await {
        Ok(courses) => (StatusCode::OK, Json(courses)).into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, Json(err)).into_response(),
    }
}

async fn create_course_handler(
    State(repo): State<CourseRepository>,
    Json(payload): Json<CreateCourseInput>,
) -> impl IntoResponse {
    let new_course = Course::new(payload.id, &payload.title, payload.published, payload.price);
    match repo.add_course(new_course).await {
        Ok(_) => (StatusCode::CREATED, Json("Course added successfully")).into_response(),
        Err(err) => (StatusCode::BAD_REQUEST, Json(err)).into_response(),
    }
}

async fn update_course_handler(
    State(repo): State<CourseRepository>,
    Path(id): Path<i8>,
    Json(payload): Json<UpdateCourseInput>,
) -> impl IntoResponse {
    match repo.update_course(id, payload).await {
        Ok(_) => (StatusCode::OK, Json("Course updated successfully")).into_response(),
        Err(err) => {
            if err.contains("not exist") {
                (StatusCode::NOT_FOUND, Json(err)).into_response()
            } else {
                (StatusCode::INTERNAL_SERVER_ERROR, Json(err)).into_response()
            }
        }
    }
}

async fn delete_course_handler(
    State(repo): State<CourseRepository>,
    Path(id): Path<i8>,
) -> impl IntoResponse {
    match repo.delete_course(id).await {
        Ok(_) => (StatusCode::OK, Json("Course deleted successfully")).into_response(),
        Err(err) => (StatusCode::NOT_FOUND, Json(err)).into_response(),
    }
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

    let repo = CourseRepository::new(initial_courses);

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/courses", get(list_courses_handler).post(create_course_handler))
        .route("/courses/{id}", put(update_course_handler).delete(delete_course_handler))
        .with_state(repo)
        .layer(cors);

    let api_routes = Router::new().nest("/api/v1", app);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("Server running on http://{}", listener.local_addr()?);
    
    axum::serve(listener, api_routes).await?;
    Ok(())
}