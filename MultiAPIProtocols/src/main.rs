use std::sync::{Arc, RwLock};

#[derive(Debug, Clone)]
struct Course {
    id: i8,
    title: String,
    published: Published,
    price: f32,
}

#[derive(Debug, PartialEq, Clone, Copy)]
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

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
enum SortStrategy {
    IdAsc,
    IdDesc,
    TitleAsc,
    TitleDesc,
    PriceAsc,
    PriceDesc,
}

#[derive(Debug, Clone, Copy)]
struct PriceRange {
    min: Option<f32>,
    max: Option<f32>,
}

#[derive(Debug, Clone)]
struct FilterCourses {
    ids: Option<Vec<i8>>,
    title: Option<String>,
    published: Option<Published>,
    price_range: Option<PriceRange>,
    sort: Option<SortStrategy>,
}

impl Default for FilterCourses {
    fn default() -> Self {
        Self {
            ids: None,
            title: None,
            published: None,
            price_range: None,
            sort: None,
        }
    }
}

struct UpdateCourse {
    title: Option<String>,
    published: Option<Published>,
    price: Option<f32>,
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

    async fn update_course(&self, id: i8, updates: UpdateCourse) -> Result<(), String> {
        let mut db = self.courses.write().map_err(|_| "Database Lock Poisoned!".to_string())?;
        let course = db.iter_mut()
            .find(|course| course.id == id)
            .ok_or_else(|| format!("Not Found Error: Course with ID {} does not exist!", id))?;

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
            return Err(format!("Validation Error: Course with ID {} already exists!", course.id));
        }
        db.push(course);
        Ok(())
    }

    async fn delete_course(&self, id: i8) -> Result<(), String> {
        let mut db = self.courses.write().map_err(|_| "Database Lock Poisoned!".to_string())?;
        let original_len = db.len();
        db.retain(|course| course.id != id);
        if db.len() == original_len {
            return Err(format!("Not Found Error: Course with ID {} does not exist!", id));
        }
        Ok(())
    }
}

#[tokio::main]
async fn main() {
    let initial_courses = vec![
        Course::new(2, "Title 2", Published::No, 10.0),
        Course::new(3, "Product 3", Published::Yes, 45.5),
        Course::new(1, "Title 1", Published::Yes, 25.0),
        Course::new(5, "Product 5", Published::No, 120.0),
        Course::new(6, "Product 6", Published::Yes, 75.0),
        Course::new(4, "Title 4", Published::Yes, 9.99),
    ];

    let repo = CourseRepository::new(initial_courses);

    println!("\n--- Adding Course ---");
    let repo_clone = repo.clone();
    let handle = tokio::spawn(async move {
        println!("Adding course with (ID : 7, Title 7, Published : YES, Price: 50.0) inside background thread...");
        if let Err(err) = repo_clone.add_course(Course::new(7, "Title 7", Published::Yes, 50.0)).await {
            println!("Error adding course in background thread: {}", err);
        }
    });
    let _ = handle.await;

    println!("\n--- Updating Course ---");
    let repo_clone = repo.clone();
    let updates = UpdateCourse {
        title: Some("Product 1".to_string()),
        published: Some(Published::No),
        price: Some(29.99),
    };
    let handle = tokio::spawn(async move {
        println!("Updating Title, Published status, and Price for Course with ID 1 inside background thread...");
        if let Err(err) = repo_clone.update_course(1, updates).await {
            println!("Error updating course in background thread: {}", err);
        }
    });
    let _ = handle.await;

    println!("\n--- Deleting Course (with ID 3) ---");
    match repo.delete_course(3).await {
        Ok(_) => println!("Successfully deleted course with ID 3"),
        Err(err) => println!("Error deleting course: {}", err),
    }
		
    println!("\n--- Fetching Courses sort by Title (Z to A) ---");
    let filter_courses = FilterCourses {
        sort: Some(SortStrategy::TitleDesc),
        ..FilterCourses::default()
    };

    if let Ok(final_courses) = repo.fetch_courses(filter_courses).await {
        println!("{:?}", final_courses);
    }
		
    println!("\n--- Fetching Courses (Published only) ---");
    let filter_courses = FilterCourses {
        published: Some(Published::Yes),
        ..FilterCourses::default()
    };

    if let Ok(published_courses) = repo.fetch_courses(filter_courses).await {
        println!("{:?}", published_courses);
    }

    println!("\n--- Fetching Courses with term Product (Unpublished only) ---");
    let filter_courses = FilterCourses {
        title: Some("Product".to_string()),
        published: Some(Published::No),
        ..FilterCourses::default()
    };

    if let Ok(unpublished_courses) = repo.fetch_courses(filter_courses).await {
        println!("{:?}", unpublished_courses);
    }
	
    println!("\n--- Fetching Courses with multiple IDs (1, 3, 5, 7) ---");
    let filter_courses = FilterCourses {
        ids: Some(vec![1, 3, 5, 7]),
        sort: Some(SortStrategy::IdAsc),
        ..FilterCourses::default()
    };

    if let Ok(matched_courses) = repo.fetch_courses(filter_courses).await {
        println!("{:?}", matched_courses);
    }

    println!("\n--- Fetching Courses with Price Range (10.00 to 60.00) ---");
    let filter_courses = FilterCourses {
        price_range: Some(PriceRange {
            min: Some(10.00),
            max: Some(60.00),
        }),
        sort: Some(SortStrategy::PriceAsc),
        ..FilterCourses::default()
    };
    if let Ok(ranged_courses) = repo.fetch_courses(filter_courses).await {
        println!("{:?}", ranged_courses);
    }
}