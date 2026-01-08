use testcontainers_modules::postgres::Postgres;
use testcontainers_modules::testcontainers::runners::AsyncRunner;
use tokio_postgres::NoTls;

#[tokio::test(flavor = "multi_thread")]
async fn postgres_container_starts_and_accepts_connections() {
    // Start a Postgres container (defaults: user=postgres, password=postgres, db=postgres)
    let container = Postgres::default().start().await.unwrap();

    // Resolve the mapped host port for Postgres
    let port = container.get_host_port_ipv4(5432).await.unwrap();

    // Build a connection string for tokio-postgres
    let conn_str = format!(
        "host=127.0.0.1 port={} user=postgres password=postgres dbname=postgres",
        port
    );

    // Connect
    let (client, connection) = tokio_postgres::connect(&conn_str, NoTls)
        .await
        .expect("connect to postgres in container");

    // Drive the connection in the background
    let conn_handle = tokio::spawn(async move {
        let _ = connection.await;
    });

    // Simple query to validate connectivity
    let row = client.query_one("SELECT 1", &[]).await.expect("query");
    let one: i32 = row.get(0);
    assert_eq!(one, 1);

    // Cleanup
    drop(client);
    let _ = conn_handle.await;
}
