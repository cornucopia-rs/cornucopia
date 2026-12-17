// This file was generated with `cornucopia`. Do not modify.

#[derive(Debug)]
pub struct CharactersByElementAndQualityParams {
    pub element: db_types::element::Element,
    pub quality: crate::types::Quality,
}
#[derive(Debug, Clone, PartialEq, serde::Serialize, Hash)]
pub struct Character {
    pub id: i32,
    pub name: db_types::string::CustomString,
    pub quality: crate::types::Quality,
    pub element: db_types::element::Element,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_date: Option<db_types::date::Date>,
}
pub struct CharacterBorrowed<'a> {
    pub id: i32,
    pub name: db_types::string::CustomStringRef<'a>,
    pub quality: crate::types::Quality,
    pub element: db_types::element::Element,
    pub release_date: Option<db_types::date::Date>,
}
impl<'a> From<CharacterBorrowed<'a>> for Character {
    fn from(
        CharacterBorrowed {
            id,
            name,
            quality,
            element,
            release_date,
        }: CharacterBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            quality,
            element: element.into(),
            release_date,
        }
    }
}
#[derive(Debug, Clone, PartialEq, serde::Serialize, Hash)]
pub struct SelectCharacterByElement {
    pub name: db_types::string::CustomString,
    pub element: db_types::element::Element,
    pub quality: crate::types::Quality,
}
pub struct SelectCharacterByElementBorrowed<'a> {
    pub name: db_types::string::CustomStringRef<'a>,
    pub element: db_types::element::Element,
    pub quality: crate::types::Quality,
}
impl<'a> From<SelectCharacterByElementBorrowed<'a>> for SelectCharacterByElement {
    fn from(
        SelectCharacterByElementBorrowed {
            name,
            element,
            quality,
        }: SelectCharacterByElementBorrowed<'a>,
    ) -> Self {
        Self {
            name: name.into(),
            element: element.into(),
            quality,
        }
    }
}
#[derive(Debug, Clone, PartialEq, serde::Serialize, Hash)]
pub struct CharactersByElementAndQuality {
    pub element: db_types::element::Element,
    pub quality: crate::types::Quality,
}
pub struct CharactersByElementAndQualityBorrowed {
    pub element: db_types::element::Element,
    pub quality: crate::types::Quality,
}
impl From<CharactersByElementAndQualityBorrowed> for CharactersByElementAndQuality {
    fn from(
        CharactersByElementAndQualityBorrowed {
            element,
            quality,
        }: CharactersByElementAndQualityBorrowed,
    ) -> Self {
        Self {
            element: element.into(),
            quality,
        }
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct CharacterQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    typed_params: Option<[(&'a (dyn postgres_types::ToSql + Sync), postgres_types::Type); N]>,
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<CharacterBorrowed, tokio_postgres::Error>,
    mapper: fn(CharacterBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> CharacterQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(CharacterBorrowed) -> R) -> CharacterQuery<'c, 'a, 's, C, R, N> {
        CharacterQuery {
            client: self.client,
            params: self.params,
            typed_params: self.typed_params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row = crate::client::async_::one(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row = crate::client::async_::opt(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct SelectCharacterByElementQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    typed_params: Option<[(&'a (dyn postgres_types::ToSql + Sync), postgres_types::Type); N]>,
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor:
        fn(&tokio_postgres::Row) -> Result<SelectCharacterByElementBorrowed, tokio_postgres::Error>,
    mapper: fn(SelectCharacterByElementBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> SelectCharacterByElementQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(SelectCharacterByElementBorrowed) -> R,
    ) -> SelectCharacterByElementQuery<'c, 'a, 's, C, R, N> {
        SelectCharacterByElementQuery {
            client: self.client,
            params: self.params,
            typed_params: self.typed_params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row = crate::client::async_::one(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row = crate::client::async_::opt(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct CharactersByElementAndQualityQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    typed_params: Option<[(&'a (dyn postgres_types::ToSql + Sync), postgres_types::Type); N]>,
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(
        &tokio_postgres::Row,
    ) -> Result<CharactersByElementAndQualityBorrowed, tokio_postgres::Error>,
    mapper: fn(CharactersByElementAndQualityBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> CharactersByElementAndQualityQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(CharactersByElementAndQualityBorrowed) -> R,
    ) -> CharactersByElementAndQualityQuery<'c, 'a, 's, C, R, N> {
        CharactersByElementAndQualityQuery {
            client: self.client,
            params: self.params,
            typed_params: self.typed_params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row = crate::client::async_::one(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row = crate::client::async_::opt(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct ElementQualityQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    typed_params: Option<[(&'a (dyn postgres_types::ToSql + Sync), postgres_types::Type); N]>,
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(
        &tokio_postgres::Row,
    ) -> Result<crate::types::ElementQualityBorrowed, tokio_postgres::Error>,
    mapper: fn(crate::types::ElementQualityBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ElementQualityQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(crate::types::ElementQualityBorrowed) -> R,
    ) -> ElementQualityQuery<'c, 'a, 's, C, R, N> {
        ElementQualityQuery {
            client: self.client,
            params: self.params,
            typed_params: self.typed_params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row = crate::client::async_::one(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row = crate::client::async_::opt(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct I32Query<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    typed_params: Option<[(&'a (dyn postgres_types::ToSql + Sync), postgres_types::Type); N]>,
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<i32, tokio_postgres::Error>,
    mapper: fn(i32) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> I32Query<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(i32) -> R) -> I32Query<'c, 'a, 's, C, R, N> {
        I32Query {
            client: self.client,
            params: self.params,
            typed_params: self.typed_params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row = crate::client::async_::one(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row = crate::client::async_::opt(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct DbtypesStringCustomStringQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    typed_params: Option<[(&'a (dyn postgres_types::ToSql + Sync), postgres_types::Type); N]>,
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(
        &tokio_postgres::Row,
    ) -> Result<db_types::string::CustomStringRef<'_>, tokio_postgres::Error>,
    mapper: fn(db_types::string::CustomStringRef<'_>) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> DbtypesStringCustomStringQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(db_types::string::CustomStringRef<'_>) -> R,
    ) -> DbtypesStringCustomStringQuery<'c, 'a, 's, C, R, N> {
        DbtypesStringCustomStringQuery {
            client: self.client,
            params: self.params,
            typed_params: self.typed_params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row = crate::client::async_::one(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row = crate::client::async_::opt(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct VecdbtypesStringCustomStringQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    typed_params: Option<[(&'a (dyn postgres_types::ToSql + Sync), postgres_types::Type); N]>,
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(
        &tokio_postgres::Row,
    ) -> Result<
        crate::ArrayIterator<'_, db_types::string::CustomStringRef<'_>>,
        tokio_postgres::Error,
    >,
    mapper: fn(crate::ArrayIterator<'_, db_types::string::CustomStringRef<'_>>) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> VecdbtypesStringCustomStringQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(crate::ArrayIterator<'_, db_types::string::CustomStringRef<'_>>) -> R,
    ) -> VecdbtypesStringCustomStringQuery<'c, 'a, 's, C, R, N> {
        VecdbtypesStringCustomStringQuery {
            client: self.client,
            params: self.params,
            typed_params: self.typed_params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row = crate::client::async_::one(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row = crate::client::async_::opt(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct CharactersStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn characters() -> CharactersStmt {
    CharactersStmt("SELECT * FROM characters", None)
}
impl CharactersStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
    ) -> CharacterQuery<'c, 'a, 's, C, Character, 0> {
        CharacterQuery {
            client,
            params: [],
            typed_params: Some([]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<CharacterBorrowed, tokio_postgres::Error> {
                    Ok(CharacterBorrowed {
                        id: row.try_get(0)?,
                        name: row.try_get(1)?,
                        quality: row.try_get(2)?,
                        element: row.try_get(3)?,
                        release_date: row.try_get(4)?,
                    })
                },
            mapper: |it| Character::from(it),
        }
    }
}
pub struct SelectCharacterByElementStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn select_character_by_element() -> SelectCharacterByElementStmt {
    SelectCharacterByElementStmt(
        "SELECT name, element, quality FROM characters WHERE element = $1",
        None,
    )
}
impl SelectCharacterByElementStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
        element: &'a db_types::element::Element,
    ) -> SelectCharacterByElementQuery<'c, 'a, 's, C, SelectCharacterByElement, 1> {
        SelectCharacterByElementQuery {
            client,
            params: [element],
            typed_params: None,
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<SelectCharacterByElementBorrowed, tokio_postgres::Error> {
                Ok(SelectCharacterByElementBorrowed {
                    name: row.try_get(0)?,
                    element: row.try_get(1)?,
                    quality: row.try_get(2)?,
                })
            },
            mapper: |it| SelectCharacterByElement::from(it),
        }
    }
}
pub struct CharactersByElementAndQualityStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn characters_by_element_and_quality() -> CharactersByElementAndQualityStmt {
    CharactersByElementAndQualityStmt(
        "SELECT element, quality FROM characters WHERE element = $1 AND quality = $2",
        None,
    )
}
impl CharactersByElementAndQualityStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
        element: &'a db_types::element::Element,
        quality: &'a crate::types::Quality,
    ) -> CharactersByElementAndQualityQuery<'c, 'a, 's, C, CharactersByElementAndQuality, 2> {
        CharactersByElementAndQualityQuery {
            client,
            params: [element, quality],
            typed_params: None,
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<CharactersByElementAndQualityBorrowed, tokio_postgres::Error> {
                Ok(CharactersByElementAndQualityBorrowed {
                    element: row.try_get(0)?,
                    quality: row.try_get(1)?,
                })
            },
            mapper: |it| CharactersByElementAndQuality::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        CharactersByElementAndQualityParams,
        CharactersByElementAndQualityQuery<'c, 'a, 's, C, CharactersByElementAndQuality, 2>,
        C,
    > for CharactersByElementAndQualityStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a CharactersByElementAndQualityParams,
    ) -> CharactersByElementAndQualityQuery<'c, 'a, 's, C, CharactersByElementAndQuality, 2> {
        self.bind(client, &params.element, &params.quality)
    }
}
pub struct ElementQualitiesStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn element_qualities() -> ElementQualitiesStmt {
    ElementQualitiesStmt(
        "SELECT ROW(element, quality)::element_quality AS element_quality FROM characters",
        None,
    )
}
impl ElementQualitiesStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
    ) -> ElementQualityQuery<'c, 'a, 's, C, crate::types::ElementQuality, 0> {
        ElementQualityQuery {
            client,
            params: [],
            typed_params: Some([]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it.into(),
        }
    }
}
pub struct CharactersByElementQualityStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn characters_by_element_quality() -> CharactersByElementQualityStmt {
    CharactersByElementQualityStmt(
        "SELECT id FROM characters WHERE ROW(element, quality)::element_quality = $1::element_quality",
        None,
    )
}
impl CharactersByElementQualityStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
        element_quality: &'a crate::types::ElementQualityBorrowed,
    ) -> I32Query<'c, 'a, 's, C, i32, 1> {
        I32Query {
            client,
            params: [element_quality],
            typed_params: None,
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it,
        }
    }
}
pub struct CharacterNamesStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn character_names() -> CharacterNamesStmt {
    CharacterNamesStmt("SELECT name FROM characters", None)
}
impl CharacterNamesStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
    ) -> DbtypesStringCustomStringQuery<'c, 'a, 's, C, db_types::string::CustomString, 0> {
        DbtypesStringCustomStringQuery {
            client,
            params: [],
            typed_params: Some([]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it.into(),
        }
    }
}
pub struct CharacterNameListsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn character_name_lists() -> CharacterNameListsStmt {
    CharacterNameListsStmt("SELECT ARRAY[name] AS names FROM characters", None)
}
impl CharacterNameListsStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
    ) -> VecdbtypesStringCustomStringQuery<'c, 'a, 's, C, Vec<db_types::string::CustomString>, 0>
    {
        VecdbtypesStringCustomStringQuery {
            client,
            params: [],
            typed_params: Some([]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it.map(|v| v.into()).collect(),
        }
    }
}
