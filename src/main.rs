use actix_web::{
	web,
	App,
	HttpServer,
	HttpResponse,
	Responder,
	Error
};
use serde::{ Serialize, Deserialize};
use std::sync::Mutex;
use sqlx::SqlitePool;

async fn hello() -> impl Responder {
	"Hello, world"
}

async fn greet(name: web::Path<String>)->impl Responder {
	let name = name.into_inner();
	format!("Hello, {}!",name)
}

#[derive(Deserialize)]
struct GreetParams {
	name: String,
	caps: Option<bool>,
}

async fn greet_query(
		params: Option<web::Query<GreetParams>>
	) -> impl Responder {
	match params {
		None => "Hello Stranger!".to_string(),
		Some(p) => {
			let p = p.into_inner();
			match p.caps {
				Some(true) => format!("Hello, {}!",p.name.to_uppercase()),
				_ => format!("Hello, {}!",p.name),
			}
		}

	}
}

#[derive(Serialize, Deserialize, sqlx::FromRow)]
struct User {
	id: i64,
	name: String,
}

async fn get_user(path: web::Path<u32>) -> web::Json<User> {
	let id = path.into_inner();
	web::Json(User {
		id: id.into(),
		name: format!("User #{}",id),
	})
}

#[derive(Serialize, Deserialize)]
struct CreateUser {
	name: String,
	age: u32,
}

async fn create_user(body: web::Json<CreateUser>) ->web::Json<CreateUser> {
	let user = body.into_inner();
	web::Json(user)
}

struct AppState {
	counter: Mutex<u32>,
}

async fn increment(data: web::Data<AppState>)-> String{
	let mut count = data.counter.lock().unwrap();
	*count += 1;
	format!("Count: {}", count)
}

async fn get_count(data: web::Data<AppState>) -> String {
	let count = data.counter.lock().unwrap();
	format!("Count: {}",count)
}

// Step 7a
async fn ping(pool: web::Data<SqlitePool>) -> String {
	match sqlx::query("SELECT 1")
	.execute(pool.get_ref())
	.await {
		Ok(_) => "DB connection OK".to_string(),
		Err(e) => format!("DB error: {}",e),
	}
}

// Step 7b
async fn add_user(
	pool: web::Data<SqlitePool>,
	body: web::Json<String>,
) -> String {
	let name = body.into_inner();

	let result = sqlx::query(
			"INSERT INTO users (name) VALUES (?)"
		)
		.bind(&name)
		.execute(pool.get_ref())
		.await
		.unwrap();

	format!("Inserted user with id: {}",result.last_insert_rowid())
}

async fn list_users(
	pool: web::Data<SqlitePool>,
) -> web::Json<Vec<User>> {
	let rows = sqlx::query("SELECT id, name FROM users")
		.fetch_all(pool.get_ref())
		.await
		.unwrap();

	let users = rows.iter()
		.map(|row| {
			use sqlx::Row;
			User {
				id: row.get("id"),
				name: row.get("name"),
			}
		})
		.collect();

	web::Json(users)
}

// --------------
// step 7c
async fn  list_users_mapped(
	pool: web::Data<SqlitePool>
) ->web::Json<Vec<User>> {
	let users = sqlx::query_as!(
			User,
			"SELECT id, name FROM users"
		)
		.fetch_all(pool.get_ref())
		.await
		.unwrap();

	web::Json(users)
}


// ---------
// Step 8a
/*
// Unsafe unwrap - thread panics
async fn list(
	pool: web::Data<SqlitePool>
)-> web::Json<Vec<User>> {
	let users = sqlx::query_as!(
			User,
			"SELECT id, name FROM users"
		)
		.fetch_all(pool.get_ref())
		.await
		.unwrap();

	web::Json(users)
}
*/

// Safe unwrap with error handling - thread remains alive
async fn list(
	pool: web::Data<SqlitePool>
) -> Result< web::Json<Vec<User>>, Error > {
	let user = sqlx::query_as!(
			User,
			"SELECT id, name FROM users"
		)
		.fetch_all(pool.get_ref())
		.await
		.map_err(actix_web::error::ErrorInternalServerError)?;

	Ok(web::Json(user))
}

// --------
// Step 8b

async fn get_by_id(
	pool: web::Data<SqlitePool>,
	id: web::Path<i64>,
) -> Result<HttpResponse , Error> {
	let user = sqlx::query_as!(
			User,
			"SELECT id, name FROM users WHERE id = ?",
			*id
		)
		.fetch_optional(pool.get_ref())
		.await
		.map_err(actix_web::error::ErrorInternalServerError)?;

	match user {
		Some(u) => Ok(HttpResponse::Ok().json(u)) ,
		None => Err(actix_web::error::ErrorNotFound("User not found")),
	}
}

// ---------
// Step 8c
/*
// unsafe variant
async delete(
	pool: web::Data<SqlitePool>,
	id: web::Path<i64>,
) -> String {
	let result = sqlx::query!(
			User,
			"DELETE FROM users WHERE id = ?",
			*id
		)
		.execute(pool.get_ref())
		.await
		.unwrap();

	match result.rows_affected() {
		0 => String::from("User not found"),
		_ => String::from("Deleted"),
	}
}
*/


async fn delete(
	pool: web::Data<SqlitePool>,
	id: web::Path<i64>,
) -> Result<HttpResponse ,Error> {
	let result = sqlx::query!(
			"DELETE FROM users WHERE id = ?",
			*id
	)
	.execute(pool.get_ref())
	.await
	.map_err(actix_web::error::ErrorInternalServerError)?;
	match result.rows_affected() {
		0 => Err(actix_web::error::ErrorNotFound("User not found")),
		_ => Ok(HttpResponse::NoContent().finish()),
	}
}

// ---------
// step 8
/*
// Unsafe variant
async fn create(
	pool: web::Data<SqlitePool>,
	body: web::Json<CreateUser>,
) -> web::Json<User> {
	let name = &body.name;

	let result = sqlx::query!(
			"INSERT INTO users (names) VALUES (?)",
			name,
		)
		.execute(pool.get_ref())
		.await
		.unwrap();

	let inserted_id = result.last_insert_rowid();

	let user = sqlx::query!(
			"SELECT id, name FROM  users WHERE ID = ?",
			inserted_id,
		)
		.fetch_one(pool.get_ref())
		.await
		.unwrap();

	use sqlx::Row;
	web::Json(User {
		id: user.get("id"),
		name: user.get("name"),
	})
}
*/

async fn create(
	pool: web::Data<SqlitePool>,
	body: web::Json<CreateUser>,
) -> Result< web::Json<User>, Error >  {
	let name = &body.name;

	let result = sqlx::query!(
			"INSERT INTO users (name) VALUES (?)",
			name
		)
		.execute(pool.get_ref())
		.await
		.map_err(actix_web::error::ErrorInternalServerError)?;

	// storing temporary variable
	let inserted_id = result.last_insert_rowid();

	let user = sqlx::query_as!(
			User,
			"SELECT id, name FROM users WHERE ID = ?",
			inserted_id
		)
		.fetch_one(pool.get_ref())
		.await
		.map_err(actix_web::error::ErrorInternalServerError)?;

	Ok(web::Json(user))
}

// ---------
// ---------

#[actix_web::main]
async fn main() -> std::io::Result<()> {
	let state = web::Data::new(AppState{
		counter: Mutex::new(0),
	});

	let pool = SqlitePool::connect("sqlite://db.sqlite3?mode=rwc")
		.await
		.expect("Failed to connect");

	let pool = web::Data::new(pool);

	sqlx::query(
			"CREATE TABLE IF NOT EXISTS users (id INTEGER PRIMARY KEY, name TEXT NOT NULL)"
		)
		.execute(pool.get_ref())
		.await
		.expect("Failed to create table");

	HttpServer::new(move || {
		App::new()
			.app_data(state.clone())
			.app_data(pool.clone())
			.route("/ping", web::get().to(ping))
			.route("/hello", web::get().to(hello))
			.route("/hello/query",web::get().to(greet_query))
			.route("/hello/{name}",web::get().to(greet))
			.route("/users/db/mapped",web::get().to(list_users_mapped))
			.route("/users/db",web::get().to(list_users))
			.route("/users/db",web::post().to(add_user))
			.route("/users/{id}",web::get().to(get_user))
			.route("/users",web::post().to(create_user))
			.route("/count",web::get().to(get_count))
			.route("/count/increment",web::post().to(increment))
			.route("/safe/users",web::post().to(create))
			.route("/safe/users", web::get().to(list))
			.route("/safe/users/{id}", web::get().to(get_by_id))
			.route("/safe/users/{id}",web::delete().to(delete))
	})
	.bind("127.0.0.1:8081")?
	.run()
	.await
}
