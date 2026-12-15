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
