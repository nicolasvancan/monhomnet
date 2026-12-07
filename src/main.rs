mod base;

use base::network::create_network;

fn main() {
    let net = create_network(10, 300, 10, 0.2, 50);

    let path = "network.html";
    std::fs::write(path, net.to_html()).expect("failed to write network.html");
    println!("Network written to {path}, open it in a browser");
}
