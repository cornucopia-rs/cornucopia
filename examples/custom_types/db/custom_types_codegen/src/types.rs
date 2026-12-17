// This file was generated with `cornucopia`. Do not modify.

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, Hash, serde::Deserialize)]
#[allow(non_camel_case_types)]
pub enum Quality {
    Sr,
    Ssr,
}
impl<'a> postgres_types::ToSql for Quality {
    fn to_sql(
        &self,
        ty: &postgres_types::Type,
        buf: &mut postgres_types::private::BytesMut,
    ) -> Result<postgres_types::IsNull, Box<dyn std::error::Error + Sync + Send>> {
        let s = match *self {
            Quality::Sr => "SR",
            Quality::Ssr => "SSR",
        };
        buf.extend_from_slice(s.as_bytes());
        std::result::Result::Ok(postgres_types::IsNull::No)
    }
    fn accepts(ty: &postgres_types::Type) -> bool {
        if ty.name() != "quality" {
            return false;
        }
        match *ty.kind() {
            postgres_types::Kind::Enum(ref variants) => {
                if variants.len() != 2 {
                    return false;
                }
                variants.iter().all(|v| match &**v {
                    "SR" => true,
                    "SSR" => true,
                    _ => false,
                })
            }
            _ => false,
        }
    }
    fn to_sql_checked(
        &self,
        ty: &postgres_types::Type,
        out: &mut postgres_types::private::BytesMut,
    ) -> Result<postgres_types::IsNull, Box<dyn std::error::Error + Sync + Send>> {
        postgres_types::__to_sql_checked(self, ty, out)
    }
}
impl<'a> postgres_types::FromSql<'a> for Quality {
    fn from_sql(
        ty: &postgres_types::Type,
        buf: &'a [u8],
    ) -> Result<Quality, Box<dyn std::error::Error + Sync + Send>> {
        match std::str::from_utf8(buf)? {
            "SR" => Ok(Quality::Sr),
            "SSR" => Ok(Quality::Ssr),
            s => Result::Err(Into::into(format!("invalid variant `{}`", s))),
        }
    }
    fn accepts(ty: &postgres_types::Type) -> bool {
        if ty.name() != "quality" {
            return false;
        }
        match *ty.kind() {
            postgres_types::Kind::Enum(ref variants) => {
                if variants.len() != 2 {
                    return false;
                }
                variants.iter().all(|v| match &**v {
                    "SR" => true,
                    "SSR" => true,
                    _ => false,
                })
            }
            _ => false,
        }
    }
}
#[derive(Debug, postgres_types::FromSql, Clone, PartialEq, serde::Serialize, Hash)]
#[postgres(name = "element_quality")]
pub struct ElementQuality {
    #[postgres(name = "element")]
    pub element: db_types::element::Element,
    #[postgres(name = "quality")]
    pub quality: Quality,
}
#[derive(Debug)]
pub struct ElementQualityBorrowed {
    pub element: db_types::element::Element,
    pub quality: Quality,
}
impl From<ElementQualityBorrowed> for ElementQuality {
    fn from(ElementQualityBorrowed { element, quality }: ElementQualityBorrowed) -> Self {
        Self {
            element: element.into(),
            quality,
        }
    }
}
impl<'a> postgres_types::FromSql<'a> for ElementQualityBorrowed {
    fn from_sql(
        ty: &postgres_types::Type,
        out: &'a [u8],
    ) -> Result<ElementQualityBorrowed, Box<dyn std::error::Error + Sync + Send>> {
        let fields = match *ty.kind() {
            postgres_types::Kind::Composite(ref fields) => fields,
            _ => unreachable!(),
        };
        let mut out = out;
        let num_fields = postgres_types::private::read_be_i32(&mut out)?;
        if num_fields as usize != fields.len() {
            return std::result::Result::Err(std::convert::Into::into(format!(
                "invalid field count: {} vs {}",
                num_fields,
                fields.len()
            )));
        }
        let _oid = postgres_types::private::read_be_i32(&mut out)?;
        let element = postgres_types::private::read_value(fields[0].type_(), &mut out)?;
        let _oid = postgres_types::private::read_be_i32(&mut out)?;
        let quality = postgres_types::private::read_value(fields[1].type_(), &mut out)?;
        Ok(ElementQualityBorrowed { element, quality })
    }
    fn accepts(ty: &postgres_types::Type) -> bool {
        ty.name() == "element_quality" && ty.schema() == "public"
    }
}
impl<'a> postgres_types::ToSql for ElementQualityBorrowed {
    fn to_sql(
        &self,
        ty: &postgres_types::Type,
        out: &mut postgres_types::private::BytesMut,
    ) -> Result<postgres_types::IsNull, Box<dyn std::error::Error + Sync + Send>> {
        let ElementQualityBorrowed { element, quality } = self;
        let fields = match *ty.kind() {
            postgres_types::Kind::Composite(ref fields) => fields,
            _ => unreachable!(),
        };
        out.extend_from_slice(&(fields.len() as i32).to_be_bytes());
        for field in fields {
            out.extend_from_slice(&field.type_().oid().to_be_bytes());
            let base = out.len();
            out.extend_from_slice(&[0; 4]);
            let r = match field.name() {
                "element" => postgres_types::ToSql::to_sql(element, field.type_(), out),
                "quality" => postgres_types::ToSql::to_sql(quality, field.type_(), out),
                _ => unreachable!(),
            };
            let count = match r? {
                postgres_types::IsNull::Yes => -1,
                postgres_types::IsNull::No => {
                    let len = out.len() - base - 4;
                    if len > i32::MAX as usize {
                        return Err(Into::into("value too large to transmit"));
                    }
                    len as i32
                }
            };
            out[base..base + 4].copy_from_slice(&count.to_be_bytes());
        }
        Ok(postgres_types::IsNull::No)
    }
    fn accepts(ty: &postgres_types::Type) -> bool {
        if ty.name() != "element_quality" {
            return false;
        }
        match *ty.kind() {
            postgres_types::Kind::Composite(ref fields) => {
                if fields.len() != 2 {
                    return false;
                }
                fields.iter().all(|f| match f.name() {
                    "element" => {
                        <db_types::element::Element as postgres_types::ToSql>::accepts(f.type_())
                    }
                    "quality" => <Quality as postgres_types::ToSql>::accepts(f.type_()),
                    _ => false,
                })
            }
            _ => false,
        }
    }
    fn to_sql_checked(
        &self,
        ty: &postgres_types::Type,
        out: &mut postgres_types::private::BytesMut,
    ) -> Result<postgres_types::IsNull, Box<dyn std::error::Error + Sync + Send>> {
        postgres_types::__to_sql_checked(self, ty, out)
    }
}
