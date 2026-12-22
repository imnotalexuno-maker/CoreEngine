# CFrame Engine privacy notice

CFrame Engine requests Roblox authorization only after the user selects **Sign in with Roblox**. The authorization page opens in the system browser. The app requests only the OpenID Connect identity scopes `openid profile`; it never asks for or receives the user's Roblox password.

The app uses Authorization Code with PKCE and validates the OAuth state returned to its temporary loopback callback. The refresh token is encrypted with an Android Keystore AES-GCM key and stored on the device. The Roblox profile name and ID are used locally to label the signed-in session. This in-development build does not send profile data or tokens to a CFrame server.

Sign out attempts to revoke the refresh token through Roblox and clears the local session even if remote revocation fails. In that case, the token may remain valid until Roblox expires or revokes it.

The OAuth Client ID is a public application identifier. No Client Secret is stored in the APK. Requests to Roblox's OAuth and user-information endpoints use HTTPS. The localhost callback listener is active only during the sign-in flow.

This notice is for an in-development build. Privacy questions can be filed in the project repository's issue tracker.
