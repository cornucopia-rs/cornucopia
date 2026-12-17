--! insert_book (author?)
INSERT INTO book (author, name) VALUES (:author, :name);

--! select_book: (author?)
SELECT * FROM book;

--! find_books: (author?)
SELECT * FROM book WHERE name = ANY (:title);

--! params_use_twice
UPDATE book SET name = :name WHERE length(name) > 42 AND length(:name) < 42;

--! params_order
UPDATE imaginary SET c=:c, a=:a, z=:a, r=:c;

--! insert_oid_fallback
INSERT INTO oid_fallback (oid_, oid_array_) VALUES (:oid_, :oid_array_);

--! select_oid_fallback
SELECT * FROM oid_fallback;