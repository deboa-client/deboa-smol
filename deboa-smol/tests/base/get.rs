#![allow(unused_variables)]
use crate::common::helpers::{create_client, create_server, protocol_version};
use deboa::TestResult;
#[cfg(feature = "rust-tls")]
use deboa::cert::IdentityExt as _;
#[cfg(any(feature = "rust-tls", feature = "native-tls"))]
use deboa::cert::{CertificateExt as _, ContentEncoding};
use deboa_smol::{
    Client,
    cert::{DeboaCertificate, DeboaIdentity},
};
use easyhttpmock_vetis_smol::{EasyHttpMock, vetis_adapter::VetisAdapter};
use macro_rules_attribute::apply;
use rstest::*;
use smol_macros::test;

#[rstest]
#[test_attr(apply(test))]
async fn test_get_http(
    create_client: Client,
    #[future] create_server: EasyHttpMock<VetisAdapter>,
    protocol_version: http::Version,
) -> TestResult<()> {
    deboa_test_utils::base::get::test_get_http(
        &create_client,
        &mut create_server.await,
        protocol_version,
    )
    .await
}

#[rstest]
#[test_attr(apply(test))]
async fn test_get_http_skip_verification(
    #[future] create_server: EasyHttpMock<VetisAdapter>,
    protocol_version: http::Version,
) -> TestResult<()> {
    let client = Client::builder()
        .certificate(DeboaCertificate::from_slice(
            deboa_test_utils::common::helpers::CA_CERT,
            ContentEncoding::DER,
        ))
        .prior_knowledge(true)
        .skip_cert_verification(true)
        .build();

    deboa_test_utils::base::get::test_skip_cert_verification(
        &client,
        &mut create_server.await,
        protocol_version,
        true,
    )
    .await
}

#[rstest]
#[test_attr(apply(test))]
async fn test_get_http_verify(
    #[future] create_server: EasyHttpMock<VetisAdapter>,
    protocol_version: http::Version,
) -> TestResult<()> {
    let client = Client::builder()
        .prior_knowledge(true)
        .skip_cert_verification(false)
        .build();

    deboa_test_utils::base::get::test_skip_cert_verification(
        &client,
        &mut create_server.await,
        protocol_version,
        false,
    )
    .await
}

#[cfg(feature = "rust-tls")]
#[rstest]
#[test_attr(apply(test))]
async fn test_get_http_mutual_authentication(
    create_client: Client,
    #[future] create_server: EasyHttpMock<VetisAdapter>,
    protocol_version: http::Version,
) -> TestResult<()> {
    let identity = DeboaIdentity::from_pkcs8(
        deboa_test_utils::common::helpers::CLIENT_CERT,
        deboa_test_utils::common::helpers::CLIENT_KEY,
        ContentEncoding::DER,
    );

    let client = Client::builder()
        .certificate(DeboaCertificate::from_slice(
            deboa_test_utils::common::helpers::CA_CERT,
            ContentEncoding::DER,
        ))
        .identity(identity)
        .prior_knowledge(true)
        .build();

    deboa_test_utils::base::get::test_get_http_mutual_authentication(
        &client,
        &mut create_server.await,
        protocol_version,
    )
    .await
}

#[cfg(feature = "native-tls")]
#[rstest]
#[test_attr(apply(test))]
async fn test_get_http_mutual_authentication_with_password(
    create_client: Client,
    #[future] create_server: EasyHttpMock<VetisAdapter>,
    protocol_version: http::Version,
) -> TestResult<()> {
    let identity = DeboaIdentity::from_pkcs12(
        deboa_test_utils::common::helpers::CLIENT_P12,
        Some("test".to_string()),
    );

    let client = Client::builder()
        .certificate(DeboaCertificate::from_slice(
            deboa_test_utils::common::helpers::CA_CERT,
            ContentEncoding::DER,
        ))
        .identity(identity)
        .prior_knowledge(true)
        .build();

    deboa_test_utils::base::get::test_get_http_mutual_authentication(
        &client,
        &mut create_server.await,
        protocol_version,
    )
    .await
}

#[rstest]
#[test_attr(apply(test))]
async fn test_get_not_found(
    create_client: Client,
    #[future] create_server: EasyHttpMock<VetisAdapter>,
    protocol_version: http::Version,
) -> TestResult<()> {
    deboa_test_utils::base::get::test_get_not_found(
        &create_client,
        &mut create_server.await,
        protocol_version,
    )
    .await
}

//
// GET INVALID SERVER
//

#[rstest]
#[test_attr(apply(test))]
async fn test_get_invalid_server(
    create_client: Client,
    #[future] create_server: EasyHttpMock<VetisAdapter>,
    protocol_version: http::Version,
) -> TestResult<()> {
    deboa_test_utils::base::get::test_get_invalid_server(&create_client, protocol_version).await
}

//
// GET BY QUERY
//

#[rstest]
#[test_attr(apply(test))]
async fn test_get_by_query(
    create_client: Client,
    #[future] create_server: EasyHttpMock<VetisAdapter>,
    protocol_version: http::Version,
) -> TestResult<()> {
    deboa_test_utils::base::get::test_get_by_query(
        &create_client,
        &mut create_server.await,
        protocol_version,
    )
    .await
}

#[rstest]
#[test_attr(apply(test))]
async fn test_try_into(
    create_client: Client,
    #[future] create_server: EasyHttpMock<VetisAdapter>,
    protocol_version: http::Version,
) -> TestResult<()> {
    deboa_test_utils::base::get::test_try_into(
        &create_client,
        &mut create_server.await,
        protocol_version,
    )
    .await
}

#[rstest]
#[test_attr(apply(test))]
async fn test_fetch_from_str(
    create_client: Client,
    #[future] create_server: EasyHttpMock<VetisAdapter>,
    protocol_version: http::Version,
) -> TestResult<()> {
    deboa_test_utils::base::get::test_fetch_from_str(
        &create_client,
        &mut create_server.await,
        protocol_version,
    )
    .await
}

#[cfg(feature = "brotli")]
#[rstest]
#[test_attr(apply(test))]
async fn test_get_brotli_compressed(create_client: Client) -> TestResult<()> {
    deboa_test_utils::base::get::test_get_brotli_compressed(&create_client, "brotli", "br").await
}

#[cfg(feature = "gzip")]
#[rstest]
#[test_attr(apply(test))]
async fn test_get_gzip_compressed(create_client: Client) -> TestResult<()> {
    deboa_test_utils::base::get::test_get_brotli_compressed(&create_client, "gzip", "gzip").await
}

#[cfg(feature = "zstd")]
#[rstest]
#[test_attr(apply(test))]
async fn test_get_zstd_compressed(create_client: Client) -> TestResult<()> {
    deboa_test_utils::base::get::test_get_brotli_compressed(&create_client, "zstd", "zstd").await
}

#[cfg(feature = "deflate")]
#[rstest]
#[test_attr(apply(test))]
async fn test_get_deflate_compressed(create_client: Client) -> TestResult<()> {
    deboa_test_utils::base::get::test_get_brotli_compressed(&create_client, "deflate", "deflate")
        .await
}
