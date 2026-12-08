## Overview
This package, `sui.rpc.v2beta`, holds APIs that are still being designed
before they are added to [`sui.rpc.v2`](../v2/README.md). APIs here may change
in backwards-incompatible ways, or be removed, until they graduate to
`sui.rpc.v2`; for that reason this package is excluded from the `buf breaking`
checks in [`buf.yaml`](../../../../buf.yaml). Do not depend on these APIs where
stability matters.

The services in this package follow the conventions of `sui.rpc.v2`
(encoding, field masks, field presence, errors and HTTP headers; see its
[README](../v2/README.md)), and reuse `sui.rpc.v2` messages directly rather
than redefining them.

The services in this package are:

- [`LedgerService`](./ledger_service.proto): `GetCheckpointParts` and
  `ListCheckpointParts`, which read checkpoints as streams of bounded-size
  [`CheckpointPart`](./checkpoint.proto)s.
- [`SubscriptionService`](./subscription_service.proto):
  `SubscribeCheckpointParts`, a real-time stream of checkpoints as
  `CheckpointPart`s.
