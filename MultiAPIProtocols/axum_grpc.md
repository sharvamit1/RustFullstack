## gRPC Commands (Windows Command Prompt)

---

### 1. Fetch All Courses (Query)
```cmd
grpcurl -plaintext -proto proto\courses.proto localhost:3000 courses.CourseService/GetCourses
```

### 2. Create Course (Mutation)
```cmd
grpcurl -plaintext -proto proto\courses.proto -d "{\"id\": 7, \"title\": \"Title 7\", \"published\": \"YES\", \"price\": 49.99}" localhost:3000 courses.CourseService/CreateCourse
```

### 3. Update Course (Mutation)
```cmd
grpcurl -plaintext -proto proto\courses.proto -d "{\"id\": 7, \"title\": \"Product 7\", \"published\": \"NO\", \"price\": 19.99}" localhost:3000 courses.CourseService/UpdateCourse
```

### 4. Delete Course (Mutation)
```cmd
grpcurl -plaintext -proto proto\courses.proto -d "{\"id\": 7}" localhost:3000 courses.CourseService/DeleteCourse
```