use karkenhead::modules::data::controllers::ws_server;

#[tokio::test]
async fn start_server_test() {
    let address = "127.0.0.1:8080";
    let server_started = ws_server::start_server(address).await;
    assert!(matches!(server_started,Ok(_)))

}