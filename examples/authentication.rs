//! Authentication example demonstrating the PKCE (Proof Key for Code Exchange) flow.
//!
//! Since late 2025, Tidal's old device/PIN OAuth flow only grants AAC 320kbps
//! quality regardless of subscription. PKCE-flow tokens still grant FLAC and
//! Hi-Res quality.
//!
//! This example shows how to:
//! - Start the PKCE authentication flow
//! - Complete authentication by pasting the redirect URL
//! - Save and restore authentication tokens

use std::io::{self, Write};
use tidalrs::TidalClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    env_logger::init();

    // Create a client with your PKCE client ID and secret.
    // The client_secret is needed for token refresh operations.
    let client_id = "your_client_id";
    let client_secret = "your_client_secret";

    let client = TidalClient::new(client_id.to_string())
        .with_client_secret(client_secret.to_string())
        .with_authz_refresh_callback(|new_authz| {
            println!("Tokens refreshed for user: {}", new_authz.user_id);
            // In a real application, you would save these tokens to persistent storage
        });

    // Start PKCE authorization
    println!("Starting PKCE authorization...");
    let login_url = client.pkce_login_url();

    println!("\nPlease complete the following steps:");
    println!("1. Open this URL in your browser:");
    println!("   {}", login_url);
    println!("2. Sign in with your Tidal account");
    println!("3. After sign-in, you'll be redirected to a page (may show as blank/error)");
    println!("4. Copy the FULL URL from your browser's address bar");
    println!("5. Paste it below and press Enter:");

    // Wait for user to paste the redirect URL
    print!("\nRedirect URL: ");
    io::stdout().flush()?;
    let mut redirect_url = String::new();
    io::stdin().read_line(&mut redirect_url)?;
    let redirect_url = redirect_url.trim();

    // Complete authorization
    println!("\nExchanging code for tokens...");
    let authz_token = client.pkce_authorize(redirect_url).await?;

    println!("\nAuthentication successful!");
    println!(
        "User: {} ({})",
        authz_token.user.username, authz_token.user.email
    );
    println!("Country: {}", authz_token.user.country_code);
    println!("User ID: {}", authz_token.user.user_id);

    // Get current tokens for saving
    if let Some(authz) = authz_token.authz() {
        println!("\nCurrent tokens:");
        println!("   Access token: {}...", &authz.access_token[..20]);
        println!("   Refresh token: {}...", &authz.refresh_token[..20]);
        println!("   User ID: {}", authz.user_id);
        println!("   Country: {:?}", authz.country_code);

        // In a real application, you would save these tokens for later use
        // For example: save_tokens_to_file(&authz);
    }

    // Test authenticated API call
    println!("\nTesting authenticated API call...");
    match client.get_user_id() {
        Some(user_id) => {
            println!("Client is authenticated for user: {}", user_id);

            // Try to get user's favorite tracks (requires authentication)
            match client.favorite_tracks(Some(0), Some(5), None, None).await {
                Ok(favorites) => {
                    println!("Found {} favorite tracks", favorites.total);
                    for fav in &favorites.items {
                        println!(
                            "   - {} by {}",
                            fav.item.title,
                            fav.item
                                .artists
                                .first()
                                .map(|a| a.name.as_str())
                                .unwrap_or("Unknown")
                        );
                    }
                }
                Err(e) => {
                    println!("Failed to get favorites: {}", e);
                }
            }
        }
        None => {
            println!("Client is not authenticated");
        }
    }

    Ok(())
}
