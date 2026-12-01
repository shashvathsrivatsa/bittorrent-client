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
    fn geolocate(&self) -> String;
}

impl Geolocation for SocketAddr {
    fn geolocate(&self) -> String {
        let reader = maxminddb::Reader::open_readfile("geolocation/GeoLite2-City.mmdb").unwrap();
        let result = reader.lookup(self.ip()).unwrap();
        let city: geoip2::City = result.decode().unwrap().unwrap();

        let loc_names = std::iter::once(city.city.names.english)
            .chain(
                city.subdivisions.iter()
                    .map(|s| s.names.english)
                    .filter(|&s| s != city.city.names.english)
            )
            .chain(std::iter::once(city.country.names.english))
            .flatten().collect::<Vec<_>>().join(", ");


        format!(
            "({}, {}) (±{}km) ({})",
            city.location.latitude.unwrap_or_default(),
            city.location.longitude.unwrap_or_default(),
            city.location.accuracy_radius.unwrap_or_default(),
            loc_names,
        )
    }
}

