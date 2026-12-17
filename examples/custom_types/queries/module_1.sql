--: Character(release_date?)

--! characters : Character
SELECT
    *
FROM
    characters;

--! select_character_by_element
SELECT
    name, element, quality
FROM
   characters
WHERE
    element = :element;

--! characters_by_element_and_quality
SELECT
    element, quality
FROM
   characters
WHERE
    element = :element AND quality = :quality;

--! element_qualities
SELECT
    ROW(element, quality)::element_quality AS element_quality
FROM
   characters;

--! characters_by_element_quality
SELECT
    id
FROM
   characters
WHERE
    ROW(element, quality)::element_quality = :element_quality::element_quality;

--! character_names
SELECT
    name
FROM
   characters;

--! character_name_lists
SELECT
    ARRAY[name] AS names
FROM
   characters;
