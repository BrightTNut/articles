use std::env;
use sqlx::{ PgPool,  postgres::PgPoolOptions, prelude::FromRow};
use actix_web::{App, HttpResponse, HttpServer, get, mime::Params, post, web::{self}};
use serde::{Deserialize, Serialize};
use dotenv::dotenv;

#[actix_web::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();

    let base_url = "postgres://postgres:Pass@21@127.0.0.1:5432/postgres";
    let base_pool = PgPoolOptions::new().connect(base_url).await?;

    let db_check = sqlx::query("SELECT 1 FROM pg_database WHERE datname = 'articles'")
        .fetch_optional(&base_pool)
        .await?;

    if db_check.is_none() {
        println!("Database 'articles' not found. Creating it now...");
        sqlx::query("CREATE DATABASE articles")
            .execute(&base_pool)
            .await?;
    }
    base_pool.close().await;
    let database_url = env::var("DATABSE_URL").expect("DATABSE_URL is missing");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS articles (
            id SERIAL PRIMARY KEY,
            heading TEXT NOT NULL,
            description TEXT NOT NULL,
            image_url TEXT NOT NULL,
            status TEXT NOT NULL,
            created_at TIMESTAMPTZ DEFAULT NOW()
        )"
    )
    .execute(&pool)
    .await?;

    println!("Database ready and Server started at http://127.0.0.1:8080");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .service(post_articles).service(get_articles)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await?;

    Ok(())
}

#[post("/articles")]
async fn post_articles(info: web::Json<Query>,data:web::Data<PgPool>)->Result<(),Box<dyn std::error::Error>>{
let article = &info.article;
        let query = sqlx::query("INSERT INTO articles (heading, description, image_url, status) 
                 VALUES ($1,$2,$3,$4);").bind(article.headline.clone()).bind(article.description.clone())
.bind(article.image_url.clone()).bind(article.status.clone())
.execute(data.get_ref()).await;

match query  {
    Ok(_) => {println!("Article {} is uploaded!!",article.headline)},
    Err(e)=> {println!("Error : {}",e)}
}
Ok(())}



#[get("/articles")]
async fn get_articles(data:web::Data<PgPool>)->Result<(),Box<dyn std::error::Error>>{

  let result = sqlx::query_as::<_, Articles>("SELECT id, heading as headline, description, image_url, status FROM articles")
        .fetch_all(data.get_ref())
        .await;

    match result {
        Ok(articles) => println!("Getted!!:{:?}",articles), 
        Err(e) => {
            println!("Failed to fetch articles: {}", e);
        }
    }
Ok(())}


#[get("/articles/{id}")]
async fn post_article(path : web::Path<i64>,info: web::Json<RQuery>,data:web::Data<PgPool>)->Result<(),Box<dyn std::error::Error>>{

let id = path.into_inner();
    let article = &info.into_inner();
   let result = sqlx::query(
        "UPDATE articles 
         SET heading = $1, description = $2, image_url = $3, status = $4 
         WHERE id = $5"
    )
    .bind(&article.headline)
    .bind(&article.description)
    .bind(&article.image_url)
    .bind(&article.status)
    .bind(id) 
    .execute(data.get_ref())
    .await;
    match result {
        Ok(articles) => println!("{:?}",articles),
        Err(e) => {
            println!("Failed to fetch articles: {}", e);
        }
    }
 Ok(())}

#[derive(Serialize,Deserialize,Debug)]
struct Query{
    pub article: Articles,

}


#[derive(Serialize,Deserialize,FromRow,Debug)]
struct   RQuery{
    pub headline: String,
    pub description:String,
    pub image_url:String,
    pub status:String,
}

#[derive(Serialize,Deserialize,FromRow,Debug)]
struct  Articles{
    pub headline: String,
    pub description:String,
    pub image_url:String,
    pub status:String,
}