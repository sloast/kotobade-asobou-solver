use fantoccini::{Client, ClientBuilder};
use std::process::{Child, Command};
use tokio;

pub struct Browser {
    client: Client,
    webdriver: Child,
}

impl Browser {
    #[tokio::main(flavor = "current_thread")]
    pub async fn new() -> Browser {
        let cmd = Command::new("geckodriver")
            .spawn()
            .expect("webdriver failed to start");
        let c = ClientBuilder::native()
            .connect("http://localhost:4444")
            .await
            .expect("failed to connect to webdriver");

        c.goto("https://taximanli.github.io/kotobade-asobou/")
            .await
            .expect("goto failed");

        return Browser {
            client: c,
            webdriver: cmd,
        };
    }

    #[tokio::main(flavor = "current_thread")]
    pub async fn shutdown(self) {
        let Browser {
            client: _,
            mut webdriver,
        } = self;
        webdriver.kill().expect("webdriver couldn't be killed");
        // client.close().await.expect("client failed to close");
    } 
}
