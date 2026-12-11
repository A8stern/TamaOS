# ADR-0005: Expanded game snapshot and separate flash journal

Status: accepted on 2026-12-11 (TAM-68).

## Context

The three device save slots use 50-byte game snapshots in 72-byte TSV1
records. Furniture and garden need 17 additional bytes. A downgraded
firmware can erase sectors it uses for TSV1, so a larger record within
those sectors would expose migrated saves to old firmware writes.

## Decision

Keep the 24 KiB legacy `tama_saves` partition at `0xfb0000`. Add a 24 KiB
`tama_saves_v2` partition at `0xfb6000` within the 16 MiB flash layout.
Each partition has two 4 KiB sectors per slot at the same relative
offsets. New firmware writes only to the new partition. Both ranges,
types, labels and encryption status are checked before opening the store.

A committed TSV2 record takes precedence within its slot, including a
deletion or an unsupported snapshot. A slot without a committed TSV2
record can load its latest committed TSV1 record. Global sequence numbers
advance within each journal. Continue selects the newest readable TSV2
slot, falling back to the newest readable TSV1 slot. Players can still
select any readable legacy slot in Saves. Boot reads legacy data in place.
The next normal save writes TSV2. Only the inactive
sector is erased on rollover, and the commit marker is written after
the record body is verified.

TSV2 is 88 bytes, with a magic value, global little-endian sequence,
slot ID, record kind, little-endian length, a 68-byte payload area,
CRC32 over the first 80 bytes, and a final aligned commit marker.
A sector holds 46 records. Steady state yields one erase per sector
per 92 slot commits, compared to 112 for TSV1. This is a count of
commits, with device-specific endurance and workload pending measurement.

The portable game keeps little-endian CRC16 and its v1–v4 loaders.
Snapshot v5 has the following layout:

| Byte offsets | Contents |
| --- | --- |
| 0 | Version 5 |
| 1–47 | v4 resident and metadata fields, including precise timer remainders |
| 48–56 | Three furniture bytes per original room, in room ID order |
| 57–64 | Two independent four-byte garden plot records |
| 65–66 | CRC16 over bytes 0–64 |

Legacy snapshots start with both new regions empty (all zero). Until a
feature lands, its populated region is treated as unsupported and
preserved on load. The garden room uses ID 3 when garden lands. The game
codec owns snapshot validation, and each storage adapter keeps its own
checkpoint and write policy. Album images have a separate storage policy.

The garden stores the flower plot first and the tree plot second. Each
plot uses a little-endian 32-bit value. Zero means empty and one means
planted and dry. Watered plots store two plus elapsed milliseconds. The
decoder rejects elapsed values past the plot's maturity time.

TAM-63 saves planting, watering and visible growth-stage transitions
through the existing checkpoints. Each save stores the full elapsed
remainder for both plots. On sudden power loss, progress since the last
successful save can be lost. The longest interval between garden
checkpoints is approximately 60 seconds of powered growth in the final
tree stage. Additional periodic firmware writes require a wear budget.

## Consequences

Pre-migration firmware continues to use its original saves. Re-upgrading
recovers the migrated save in each slot. Progress made on a downgraded
firmware stays in the legacy journal. The two versions' progress is
independent once a slot has migrated. Both partitions survive normal
firmware flashes. A full-chip erase destroys both.

## Validation

Test exact legacy snapshot restoration, simulator reopen, partition bounds,
TSV1 and TSV2 slot ordering, committed deletes, and interruption of the
first migration, normal append and rollover. Cross-build and check the
image and partition table. Separately verify upgrade, downgrade with a
legacy save, re-upgrade and reset on an ESP32-S3.
