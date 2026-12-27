use orchestration_core::peer_address::ENDPOINT_PUBLIC_KEY_LENGTH;
use orchestration_security::error::SecurityError;
use orchestration_security::request_signing::{
    RequestReceiver, sign_request, verify_request,
};
use proptest::prelude::*;

use crate::signer_support::{open_signer, receiver_strategy};
use crate::support::{
    flip_bit, message_strategy, moment_strategy, secret_strategy,
};

const METHOD: &str = "POST";
const PATH: &str = "/runs";

proptest! {
    #[test]
    fn test_verify_request_property_a_request_for_another_server_fails(
        secret in secret_strategy(),
        [receiver, other_receiver] in [
            receiver_strategy(),
            receiver_strategy(),
        ],
        body in message_strategy(),
        timestamp in moment_strategy(),
    ) {
        prop_assume!(receiver != other_receiver);
        let signer = open_signer(&secret)?;
        let signature = sign_request(
            &signer.identity,
            &receiver,
            METHOD,
            PATH,
            timestamp,
            &body,
        )?;

        let verify_at = |server: &RequestReceiver| {
            verify_request(
                &signature,
                &signer.signer_key,
                server,
                METHOD,
                PATH,
                timestamp,
            )
        };

        prop_assert_eq!(verify_at(&receiver), Ok(()));
        prop_assert_eq!(
            verify_at(&other_receiver),
            Err(SecurityError::InvalidSignature)
        );
    }

    #[test]
    fn test_verify_request_property_one_wrong_key_bit_fails(
        secret in secret_strategy(),
        endpoint_public_key in any::<[u8; ENDPOINT_PUBLIC_KEY_LENGTH]>(),
        position in any::<usize>(),
        bit in any::<u8>(),
        timestamp in moment_strategy(),
    ) {
        let signer = open_signer(&secret)?;
        let similar_key = flip_bit(&endpoint_public_key, position, bit);
        let similar_server =
            RequestReceiver::PeerServer(similar_key.as_slice().try_into()?);
        let signature = sign_request(
            &signer.identity,
            &RequestReceiver::PeerServer(endpoint_public_key),
            METHOD,
            PATH,
            timestamp,
            &[],
        )?;

        let verification = verify_request(
            &signature,
            &signer.signer_key,
            &similar_server,
            METHOD,
            PATH,
            timestamp,
        );

        prop_assert_eq!(verification, Err(SecurityError::InvalidSignature));
    }
}
