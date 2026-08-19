## GraphiQL Playground Commands

### 1. Fetch & Filter Courses

#### Basic Filtering
* **Filter by List of IDs**:
  ```graphql
  query {
    courses(ids:[1,3,5,7]) {
      id
      title
      price
      published
    }
  }
  ```
* **Filter by Publication Status**:
  ```graphql
  query {
    courses(published: YES) {
      id
      title
      price
      published
    }
  }
  ```
* **Filter by Fuzzy Title Case-Insensitive Matching**:
  ```graphql
  query {
    courses(title: "product") {
      id
      title
      price
      published
    }
  }
  ```

#### Simplified Sorting
* **Sort by Price (Highest to Lowest)**:
  ```graphql
  query {
    courses(sort: PRICE_DESC) {
      id
      title
      price
      published
    }
  }
  ```
* **Sort by Title (A to Z)**:
  ```graphql
  query {
    courses(sort: TITLE_ASC) {
      id
      title
      price
      published
    }
  }
  ```

#### Price Bounds Filters
* **Bounded Range Filter (Between \₹10 and \₹50, sorted low to high)**:
  ```graphql
  query {
    courses(priceRange: { min: 10.0, max: 50.0 }, sort: PRICE_ASC) {
      id
      title
      price
      published
    }
  }
  ```
* **Upper Bounded Only (Under \₹30)**:
  ```graphql
  query {
    courses(priceRange: { max: 30.0 }) {
      id
      title
      price
      published
    }
  }
  ```
* **Lower Bounded Only (\₹50 and above, sorted low to high)**:
  ```graphql
  query {
    courses(priceRange: { min: 50.0 }, sort: PRICE_ASC) {
      id
      title
      price
      published
    }
  }
  ```

#### Advanced Combinations
* **Published courses under \₹50, sorted by Title (A-Z)**:
  ```graphql
  query {
    courses(published: YES, priceRange: { max: 50.0 }, sort: TITLE_ASC) {
      id
      title
      price
      published
    }
  }
  ```
* **Unpublished items with "product" between \₹10-\₹150, sorted by Newest ID**:
  ```graphql
  query {
    courses(
      published: NO
      title: "product"
      priceRange: { min: 10.0, max: 150.0 }
      sort: ID_DESC
    ) {
      id
      title
      price
      published
    }
  }
  ```
* **Published courses sorted by Price (Low to High)**:
  ```graphql
  query {
    courses(published: YES, sort: PRICE_ASC) {
      id
      title
      price
      published
    }
  }
  ```

#### Edge Cases & Base Bounds
* **Single exact ID lookup**:
  ```graphql
  query {
    courses(ids:[5]) {
      id
      title
      price
      published
    }
  }
  ```
* **No Match Boundary (Returns empty list `[]`)**:
  ```graphql
  query {
    courses(priceRange: { min: 500.0, max: 1000.0 }) {
      id
      title
      price
      published
    }
  }
  ```
* **String Miss Boundary (Returns empty list `[]`)**:
  ```graphql
  query {
    courses(title: "NonExistentCourseName") {
      id
      title
      price
      published
    }
  }
  ```
* **Base Endpoint (Returns everything using default ID Ascending order)**:
  ```graphql
  query {
    courses {
      id
      title
      price
      published
    }
  }
  ```

---

### 2. Mutation Commands

#### Create Course
```graphql
mutation {
  createCourse(input: {
    id: 7
    title: "Title 7"
    published: YES
    price: 49.99
  }) {
    id
    title
    published
    price
  }
}
```

#### Update Course
```graphql
mutation {
  updateCourse(id: 7, input: {
    title: "Product 7"
    published: NO
    price: 19.99
  }) {
    id
    title
    published
    price
  }
}
```

#### Delete Course
```graphql
mutation {
  deleteCourse(id: 7)
}
```
