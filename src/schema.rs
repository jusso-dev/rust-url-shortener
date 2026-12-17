diesel::table! {
    urls (id) {
        id -> Int4,
        short_url -> Varchar,
        long_url -> Varchar,
        created_at -> Timestamp,
    }
}
