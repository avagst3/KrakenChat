

<div style="text-align: center;">
<img src="./assets/logo.png"
     alt="icon"
     style="float: center; margin-right: 10px;" />
</div>
A high-security messaging server build with Rust ans SocketIO. This server provide a real-time communication 
backbonne for all your messaging app. It use a no log politcy and Eliptic curve encryption system to
enure your privacy

<div style="background-color: yellow;color:black; display:flex; justify-content: center; border-radius:16px;flex-direction:column; align-items:center;margin-top:20px">

<h1 style="color:black;"> Project in devellopement</h1>
<p>Do not use this project now</p>
</div>

## Prerequisites

- Docker > 4.4.0
- Rustc > 1.90.0
- Postgresql > 16.10 (only command line tools)
- Perl > 5.42.0

Add Postgres to your environment variable (Windows) :

```
setx PQ_LIB_DIR “C:\Program Files\PostgreSQL\16\lib”
```
add Perl to your path (Windows):

```
setx PATH "%PATH%;C:\Strawberry\perl\bin"
```

## Getting Started

ollow these steps to get your server up and running.

1. Cloning the Repository

``` shell
git clone https://github.com/avagst3/KrakenChat.git
cd KrakenChat
```

2. Configuration

No speciaconfiguration required for the moment. The WebSocket address is currently set in the main.rs file.


3. Building and Running

Use Cargo to build and run the project. The --release flag is highly recommended for optimal performance in a production environment.

Development:
``` shell
cargo run
```

Tests:
``` shell
cargo test
```

Production (Optimized):

``` shell
cargo build --release
./target/release/[PROJECT_NAME]
```

The server will start and listen on the configured port.

## API and Usage

The server exposes a single WebSocket endpoint for client connections.

### EndPoints

| Endpoint |  Description |
| :--- | :--- |
| `/v1` |  Access to the version one of the API |


### Connection to the server

To connect and communicate to the server you need to use one of the langages who provide client 
implementations of SocketIO.

See [SoecketIO official documentation](https://socket.io/docs/v4/) to look witch language use.

For Flutter user whe provide a [ready to use client](https://github.com/avagst3/kraken_client). 
Where all server connexion and event are already implemented. 


### SocketIO events

#### Client events

<!-- | Event Name | Data Structure (Rust/JSON Schema) | Description |
| :--- | :--- | :--- |
| `` |    | | -->

| Event Name | Data Structure (Rust/JSON Schema) | Description |
| :--- | :--- | :--- |
| `client_key` | {<br> "user_Point" : <br>{ x: [String,BigUint],<br>y: [String,BigUint] }<br> }   | The user send his public point to the server. Will trigger an ``error`` or ``server_key`` event|

| Event Name | Data Structure (Rust/JSON Schema) | Description |
| :--- | :--- | :--- |
| `sign` | {<br>"username": String,<br> "password" : String, <br>"profile_picutre" : String<br>}   | Event to sign a new user. There is no special requirements for the password lenght. The image format is also not specified as the image will be save in a .txt file. Will trigger an ``error`` or ``logged`` event|

| Event Name | Data Structure (Rust/JSON Schema) | Description |
| :--- | :--- | :--- |
| `log` |  {<br>"username": String,<br> "password" : String, <br>}  | Event to log a user. Will trigger an ``error`` or ``logged`` event  |

| Event Name | Data Structure (Rust/JSON Schema) | Description |
| :--- | :--- | :--- |
| `messsage` | {<br> "channel_id": String,<br>"content": String <br>}   | event to handle client message in a channel . Will trigger an ``error`` or ``broadcast`` event |

| Event Name | Data Structure (Rust/JSON Schema) | Description |
| :--- | :--- | :--- |
| `update_picture_request` | {"picture":String}   | When the user want to update his profile picture. Will trigger an ``error`` or ``picture_updated`` event | 