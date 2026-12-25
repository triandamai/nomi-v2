use nomi_app::listen_address;

#[test]
fn the_server_listens_everywhere_on_8080_unless_told_where() {
    assert_eq!(listen_address(None), "0.0.0.0:8080");
    assert_eq!(listen_address(Some("127.0.0.1:8090")), "127.0.0.1:8090");
}
