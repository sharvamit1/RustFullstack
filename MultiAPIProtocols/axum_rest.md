## Testing URLs

### 1. Fetch & Filter Courses

#### Basic Filtering
* **Filter by List of IDs**:
  ```text
  http://localhost:3000/api/v1/courses?ids=1,3,5,7,9
  ```
* **Filter by Publication Status**:
  ```text
  http://localhost:3000/api/v1/courses?published=Yes
  ```
* **Filter by Fuzzy Title Case-Insensitive Matching**:
  ```text
  http://localhost:3000/api/v1/courses?title=product
  ```

#### Simplified Sorting
* **Sort by Price (Highest to Lowest)**:
  ```text
  http://localhost:3000/api/v1/courses?sort=price_desc
  ```
* **Sort by Title (A to Z)**:
  ```text
  http://localhost:3000/api/v1/courses?sort=title_asc
  ```

#### Price Bounds Filters
* **Bounded Range Filter (Between \$10 and \$50, sorted low to high)**:
  ```text
  http://localhost:3000/api/v1/courses?min_price=10&max_price=50&sort=price_asc
  ```
* **Upper Bounded Only (Under \$30)**:
  ```text
  http://localhost:3000/api/v1/courses?max_price=30
  ```
* **Lower Bounded Only (\$50 and above, sorted low to high)**:
  ```text
  http://localhost:3000/api/v1/courses?min_price=50&sort=price_asc
  ```

#### Advanced Combinations
* **Published courses under \$50, sorted by Title (A-Z)**:
  ```text
  http://localhost:3000/api/v1/courses?published=Yes&max_price=50&sort=title_asc
  ```
* **Unpublished items with "product" between \$10-\$150, sorted by Newest ID**:
  ```text
  http://localhost:3000/api/v1/courses?published=No&title=product&min_price=10&max_price=150&sort=id_desc
  ```
* **Published courses sorted by Price (Low to High)**:
  ```text
  http://localhost:3000/api/v1/courses?published=Yes&sort=price_asc
  ```
* **Targeted ID subset matching a string, sorted by Title (Z-A)**:
  ```text
  http://localhost:3000/api/v1/courses?ids=1,3,5&title=product&sort=title_desc
  ```

#### Edge Cases & Base Bounds
* **Single exact ID lookup**:
  ```text
  http://localhost:3000/api/v1/courses?ids=4
  ```
* **No Match Boundary (Returns empty list `[]`)**:
  ```text
  http://localhost:3000/api/v1/courses?min_price=500&max_price=1000
  ```
* **String Miss Boundary (Returns empty list `[]`)**:
  ```text
  http://localhost:3000/api/v1/courses?title=NonExistentCourseName
  ```
* **Resilient Parsing (Skips unparseable text, queries valid IDs `1` and `3`)**:
  ```text
  http://localhost:3000/api/v1/courses?ids=1,abc,3,hello
  ```
* **Base Endpoint (Returns everything using default ID Ascending order)**:
  ```text
  http://localhost:3000/api/v1/courses
  ```

---

### 💻 Mutation Commands (Windows Command Prompt - `cmd`)

#### Create Course
`POST /api/v1/courses`
```cmd
curl -X POST http://localhost:3000/api/v1/courses -H "Content-Type: application/json" -d "{\"id\":7,\"title\":\"Advanced Rust Programming\",\"published\":\"Yes\",\"price\":49.99}"
```

#### Update Course
`PUT /api/v1/courses/{id}`
```cmd
curl -X PUT http://localhost:3000/api/v1/courses/7 -H "Content-Type: application/json" -d "{\"title\":\"Title 7\",\"published\":\"No\",\"price\":19.99}"
```

#### Delete Course
`DELETE /api/v1/courses/{id}`
```cmd
curl -X DELETE http://localhost:3000/api/v1/courses/7
```