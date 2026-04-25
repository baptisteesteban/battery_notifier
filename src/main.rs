use zbus::fdo::PropertiesProxy;
use zbus::{Connection, Result};

#[tokio::main]
async fn main() -> Result<()> {
    let connection = Connection::system().await.unwrap();
    let props = PropertiesProxy::builder(&connection)
        .destination("org.freedesktop.UPower")
        .unwrap()
        .path("/org/freedesktop/UPower/devices/battery_BAT0")
        .unwrap()
        .build()
        .await
        .unwrap();

    let percentage = props
        .get(
            "org.freedesktop.UPower.Device".try_into().unwrap(),
            "Percentage",
        )
        .await
        .unwrap()
        .to_string();

    println!("Battery: {}%", percentage);
    Ok(())
}
