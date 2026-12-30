# Tasks

## 1. Implementation and hardware-free verification

- [x] 1.1 Add manifest-scoped connected discovery and enable it for the IK-1; verify filtered discovery and read-only permissions with fixtures.
- [x] 1.2 Run the format, full test and strict OpenSpec checks. All passed on Apple Silicon macOS.
- [x] 1.3 Verify that grant revocation sends final writes while a connected lookup is still pending, and test which link ownership transitions invoke native disconnect.

## 2. Physical read-only verification

- [x] 2.1 Restart the isolated macOS trial and request battery using `synapsectl`; record the result without issuing physical writes or changing pairing. The physical IK-1 reported 89% (`Ok`) after restart. A separate CoreBluetooth probe still found the system link after shutdown; companion-app authentication was not exercised.
