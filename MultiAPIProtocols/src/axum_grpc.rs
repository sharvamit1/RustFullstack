use std::sync::{Arc, RwLock};
use tonic::{Request, Response, Status};

pub mod courses_proto {
    tonic::include_proto!("courses");
}
use courses_proto::course_service_server::{CourseService, CourseServiceServer};
use courses_proto::{
    CourseModel, CoursesResponse, CreateCourseRequest, DeleteCourseRequest,
    DeleteCourseResponse, FilterCoursesRequest, PublishedStatus, SortStrategy,
    UpdateCourseRequest,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Published {
    Yes,
    No,
}

impl From<PublishedStatus> for Published {
    fn from(status: PublishedStatus) -> Self {
        match status {
            PublishedStatus::No => Published::No,
            _ => Published::Yes,
        }
    }
}

impl From<Published> for PublishedStatus {
    fn from(p: Published) -> Self {
        match p {
            Published::Yes => PublishedStatus::Yes,
            Published::No => PublishedStatus::No,
        }
    }
}

#[derive(Debug, Clone)]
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

struct MyCourseGrpcService {
    repo: CourseRepository,
}

#[tonic::async_trait]
impl CourseService for MyCourseGrpcService {
    async fn get_courses(
        &self,
        request: Request<FilterCoursesRequest>,
    ) -> Result<Response<CoursesResponse>, Status> {
        let req = request.into_inner();
        let db = self.repo.courses.read()
            .map_err(|_| Status::internal("Database Lock Poisoned!"))?;

        let filter_published = req.published.and_then(|p| {
            let status = PublishedStatus::try_from(p).unwrap_or(PublishedStatus::Unspecified);
            if status == PublishedStatus::Unspecified {
                None
            } else {
                Some(Published::from(status))
            }
        });

        let mut results: Vec<Course> = db
            .iter()
            .filter(|course| {
                let matches_id = req.ids.is_empty() || req.ids.contains(&course.id);
                let matches_published = filter_published.map_or(true, |p| course.published == p);
                let matches_title = req.title.as_ref().map_or(true, |term| {
                    course.title.to_lowercase().contains(&term.to_lowercase())
                });
                let matches_price = req.price_range.as_ref().map_or(true, |range| {
                    let min_ok = range.min.map_or(true, |min_val| course.price >= min_val);
                    let max_ok = range.max.map_or(true, |max_val| course.price <= max_val);
                    min_ok && max_ok
                });

                matches_id && matches_published && matches_title && matches_price
            })
            .cloned()
            .collect();

        let sort_strat = req.sort.map(|s| SortStrategy::try_from(s).unwrap_or(SortStrategy::IdAsc)).unwrap_or(SortStrategy::IdAsc);
        match sort_strat {
            SortStrategy::IdAsc => results.sort_by_key(|c| c.id),
            SortStrategy::IdDesc => results.sort_by_key(|c| std::cmp::Reverse(c.id)),
            SortStrategy::TitleAsc => results.sort_by(|a, b| a.title.cmp(&b.title)),
            SortStrategy::TitleDesc => results.sort_by(|a, b| b.title.cmp(&a.title)),
            SortStrategy::PriceAsc => results.sort_by(|a, b| a.price.partial_cmp(&b.price).unwrap_or(std::cmp::Ordering::Equal)),
            SortStrategy::PriceDesc => results.sort_by(|a, b| b.price.partial_cmp(&a.price).unwrap_or(std::cmp::Ordering::Equal)),
        }

        let models = results.into_iter().map(|c| CourseModel {
            id: c.id,
            title: c.title,
            published: PublishedStatus::from(c.published) as i32,
            price: c.price,
        }).collect();

        Ok(Response::new(CoursesResponse { courses: models }))
    }

    async fn create_course(
        &self,
        request: Request<CreateCourseRequest>,
    ) -> Result<Response<CourseModel>, Status> {
        let req = request.into_inner();
        let mut db = self.repo.courses.write()
            .map_err(|_| Status::internal("Database Lock Poisoned!"))?;

        if db.iter().any(|c| c.id == req.id) {
            return Err(Status::already_exists(format!("Course with ID {} already exists!", req.id)));
        }

        let pub_enum = Published::from(PublishedStatus::try_from(req.published).unwrap_or(PublishedStatus::Yes));
        let new_course = Course::new(req.id, &req.title, pub_enum, req.price);
        
        db.push(new_course.clone());

        Ok(Response::new(CourseModel {
            id: new_course.id,
            title: new_course.title,
            published: req.published,
            price: new_course.price,
        }))
    }

    async fn update_course(
        &self,
        request: Request<UpdateCourseRequest>,
    ) -> Result<Response<CourseModel>, Status> {
        let req = request.into_inner();
        let mut db = self.repo.courses.write()
            .map_err(|_| Status::internal("Database Lock Poisoned!"))?;

        let course = db.iter_mut()
            .find(|c| c.id == req.id)
            .ok_or_else(|| Status::not_found(format!("Course with ID {} does not exist!", req.id)))?;

        if let Some(new_title) = req.title {
            course.title = new_title;
        }
        if let Some(new_status) = req.published {
            course.published = Published::from(PublishedStatus::try_from(new_status).unwrap_or(PublishedStatus::Yes));
        }
        if let Some(new_price) = req.price {
            course.price = new_price;
        }

        Ok(Response::new(CourseModel {
            id: course.id,
            title: course.title.clone(),
            published: PublishedStatus::from(course.published) as i32,
            price: course.price,
        }))
    }

    async fn delete_course(
        &self,
        request: Request<DeleteCourseRequest>,
    ) -> Result<Response<DeleteCourseResponse>, Status> {
        let req = request.into_inner();
        let mut db = self.repo.courses.write()
            .map_err(|_| Status::internal("Database Lock Poisoned!"))?;

        let original_len = db.len();
        db.retain(|c| c.id != req.id);

        if db.len() == original_len {
            return Err(Status::not_found(format!("Course with ID {} does not exist!", req.id)));
        }

        Ok(Response::new(DeleteCourseResponse { success: true }))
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

    let repo = CourseRepository {
        courses: Arc::new(RwLock::new(initial_courses)),
    };

    let axum_app = axum::Router::new()
        .route("/api/v1/health", axum::routing::get(|| async { "Healthy" }))
        .with_state(repo.clone());

    let grpc_service = CourseServiceServer::new(MyCourseGrpcService { repo });

    let multiplex_service = axum::Router::new()
        .fallback_service(axum_app)
        .route("/courses.CourseService/{*wildcard}", axum::routing::any_service(grpc_service));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("Dual REST/gRPC Server processing cleanly on http://localhost:3000");

    axum::serve(listener, multiplex_service).await?;
    Ok(())
}