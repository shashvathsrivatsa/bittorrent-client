use crate::*;

// ——— Traits —————————————————————————————————————————————————————————————————————————————————————————————————————————

// Hex
pub trait Hex {
    fn hex(&self) -> String;
}

impl Hex for [u8; 20] {
    fn hex(&self) -> String {
        self.iter().map(|b| format!("{:02x}", b)).collect::<String>()
    }
}

// Geolocation
pub trait Geolocation {
    fn geolocation(&self) -> String;
}

impl Geolocation for SocketAddr {
    fn geolocation(&self) -> String {
        let reader = maxminddb::Reader::open_readfile("geolocation/GeoLite2-City.mmdb").unwrap();
        let result = reader.lookup(self.ip()).unwrap();
        let city: geoip2::City = result.decode().unwrap().unwrap();

        format!(
            "({}, {}) (±{}km) ({}, {}, {})",
            city.location.latitude.unwrap_or_default(),
            city.location.longitude.unwrap_or_default(),
            city.location.accuracy_radius.unwrap_or_default(),
            city.city.names.english.unwrap_or("?"),
            if let Some(subdivision) = city.subdivisions.first() {
                subdivision.names.english.unwrap_or("?")
            } else {
                "?"
            },
            city.country.names.english.unwrap_or("?"),
        )
    }
}

