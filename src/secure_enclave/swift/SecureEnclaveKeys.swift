import CryptoKit
import Foundation
import Security

private typealias EnclaveKey = SecureEnclave.P256.KeyAgreement.PrivateKey
private typealias PartnerKey = P256.KeyAgreement.PublicKey

private let partnerKeyLength = 64
private let storeKeyLength = 32
private let storeKeyPurpose = Data("agents-orchestration identity store".utf8)

@_cdecl("secure_enclave_is_available")
public func secureEnclaveIsAvailable() -> Bool {
  SecureEnclave.isAvailable
}

@_cdecl("secure_enclave_make_key")
public func secureEnclaveMakeKey(
  _ keyHandle: UnsafeMutablePointer<UInt8>,
  _ capacity: Int
) -> Int {
  guard let madeHandle = try? makeKeyHandle(),
    madeHandle.count <= capacity
  else {
    return 0
  }
  madeHandle.copyBytes(to: keyHandle, count: madeHandle.count)
  return madeHandle.count
}

@_cdecl("secure_enclave_derive_store_key")
public func secureEnclaveDeriveStoreKey(
  _ keyHandle: UnsafePointer<UInt8>,
  _ keyHandleLength: Int,
  _ storeKey: UnsafeMutablePointer<UInt8>
) -> Bool {
  let handle = Data(bytes: keyHandle, count: keyHandleLength)
  guard let derivedKey = try? deriveStoreKey(handle) else {
    return false
  }
  derivedKey.withUnsafeBytes { derivedBytes in
    UnsafeMutableRawBufferPointer(start: storeKey, count: storeKeyLength)
      .copyMemory(from: derivedBytes)
  }
  return true
}

private func makeKeyHandle() throws -> Data? {
  guard
    let accessControl = SecAccessControlCreateWithFlags(
      kCFAllocatorDefault,
      kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly,
      .privateKeyUsage,
      nil
    )
  else {
    return nil
  }
  let enclaveKey = try EnclaveKey(accessControl: accessControl)
  let partnerKey = P256.KeyAgreement.PrivateKey().publicKey
  return partnerKey.rawRepresentation + enclaveKey.dataRepresentation
}

private func deriveStoreKey(_ keyHandle: Data) throws -> SymmetricKey {
  let partnerKey = try PartnerKey(
    rawRepresentation: keyHandle.prefix(partnerKeyLength)
  )
  let enclaveKey = try EnclaveKey(
    dataRepresentation: Data(keyHandle.dropFirst(partnerKeyLength))
  )
  let sharedSecret = try enclaveKey.sharedSecretFromKeyAgreement(
    with: partnerKey
  )
  return sharedSecret.x963DerivedSymmetricKey(
    using: SHA256.self,
    sharedInfo: storeKeyPurpose,
    outputByteCount: storeKeyLength
  )
}
