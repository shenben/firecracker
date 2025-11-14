// Copyright 2024 Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0

use vmm::rpc_interface::VmmAction;
use vmm::vmm_config::memory::PinPagesConfig;

use super::super::parsed_request::{ParsedRequest, RequestError};
use super::super::request::{Body, Method};

pub(crate) fn parse_put_memory(
    body: &Body,
    request_type_from_path: Option<&str>,
) -> Result<ParsedRequest, RequestError> {
    match request_type_from_path {
        Some("pin-pages") => parse_put_memory_pin_pages(body),
        _ => Err(RequestError::InvalidPathMethod(
            format!("/memory/{}", request_type_from_path.unwrap_or("")),
            Method::Put,
        )),
    }
}

pub(crate) fn parse_get_memory(
    request_type_from_path: Option<&str>,
) -> Result<ParsedRequest, RequestError> {
    match request_type_from_path {
        Some("working-set") => Ok(ParsedRequest::new_sync(VmmAction::GetWorkingSet)),
        _ => Err(RequestError::InvalidPathMethod(
            format!("/memory/{}", request_type_from_path.unwrap_or("")),
            Method::Get,
        )),
    }
}

fn parse_put_memory_pin_pages(body: &Body) -> Result<ParsedRequest, RequestError> {
    let pin_pages_config = serde_json::from_slice::<PinPagesConfig>(body.raw())?;
    Ok(ParsedRequest::new_sync(VmmAction::PinPages(pin_pages_config)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api_server::parsed_request::tests::vmm_action_from_request;

    #[test]
    fn test_parse_put_memory_pin_pages() {
        let body = r#"{
            "page_ranges": [
                {
                    "guest_address": 4096,
                    "size": 4096
                },
                {
                    "guest_address": 8192,
                    "size": 8192
                }
            ]
        }"#;
        let parsed_request = parse_put_memory(&Body::new(body), Some("pin-pages")).unwrap();
        let action = vmm_action_from_request(parsed_request);
        
        match action {
            VmmAction::PinPages(config) => {
                assert_eq!(config.page_ranges.len(), 2);
                assert_eq!(config.page_ranges[0].guest_address, 4096);
                assert_eq!(config.page_ranges[0].size, 4096);
                assert_eq!(config.page_ranges[1].guest_address, 8192);
                assert_eq!(config.page_ranges[1].size, 8192);
            }
            _ => panic!("Expected PinPages action"),
        }
    }

    #[test]
    fn test_parse_put_memory_invalid_path() {
        parse_put_memory(&Body::new("{}"), Some("invalid")).unwrap_err();
        parse_put_memory(&Body::new("{}"), None).unwrap_err();
    }
}

