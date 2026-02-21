#[cfg(test)]
mod tests {
    use tauri_app_lib::GeoLocation;

    #[test]
    fn diagnose_refraction_and_sd() {
        // COPY Refraction Function Logic locally to test
        let calculate_refraction = |h_input: f64, temp: f64| -> f64 {
            let pressure = 1010.0;
            if h_input <= -2.0 {
                return 0.0;
            }
            let h = h_input;
            let term1 = h + 7.31 / (h + 4.4);
            let r = 1.0 / term1.to_radians().tan() + 0.0013515;
            let term2 = 14.7 * r / 60.0 + 13.0;
            let dr1 = -0.06 * term2.to_radians().sin();
            let dr2 = (pressure / 1010.0) * (283.0 / (273.0 + temp));
            (r + dr1 / 60.0) * dr2
        };

        println!("--- Refraction Diagnosis (Target: 35.2') ---");
        let inputs = vec![0.0, -0.1, -0.27, -0.3, -0.5, -0.83, -0.855];
        for h in inputs {
            let r = calculate_refraction(h, 10.0);
            println!("h={:.4}, Ref={:.4}'", h, r);
        }

        println!("\n--- Full Run Diagnosis ---");
        let location = GeoLocation {
            name: Some("Pelabuhan Ratu".to_string()),
            latitude: -(7.0 + 4.0 / 60.0 + 26.0 / 3600.0),
            longitude: 106.0 + 31.0 / 60.0 + 53.0 / 3600.0,
            elevation: 50.0,
            timezone: 7.0,
        };
        let result = tauri_app_lib::commands::hilal::calculate_hilal_visibility_command(
            location.clone(),
            2026,
            2,
            17,
            tauri_app_lib::astronomy::astro_provider::EngineType::Meeus,
        )
        .unwrap();
        let ep = result.ephemeris;

        let sun_alt = ep.sun_altitude_airy_geo - (ep.sun_refraction / 60.0); // Recover approx airless
        println!(
            "Sun Alt Geo Airless (Recovered from Geo Airy): {:.6}",
            sun_alt
        );

        println!(
            "Moon SD (implied from Upper-Center): {:.4}'",
            (ep.upper_limb_altitude_topo - ep.center_altitude_topo).abs() * 60.0
        );
        println!("Moon Topo Upper: {:.6}", ep.upper_limb_altitude_topo);
        println!("Moon Topo Center: {:.6}", ep.center_altitude_topo);

        // Check what h was used for verified Ref
        println!("Sun Refraction Output: {:.4}", ep.sun_refraction);
    }
}
