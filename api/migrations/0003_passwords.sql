alter table users
    add column password_hash text;

alter table users
    add constraint users_password_hash_not_blank
    check (password_hash is null or length(password_hash) > 0);
