# Krakenhead

## Setup

### Must have before run the project :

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
Finally run the project:

```
cargo run
```

## Run test

to avoid sqlite lock error : 

```
cargo test -- --test-threads=1
```

