//! Stable process identities and reusable scheduler-owned storage slots.
//! Identity allocation is monotonic; retiring a process releases its slot
//! without allowing a stale `ThreadId` to address the next occupant.

use super::{Process, Value};
use solveig_base::FxHashMap;

/// Stable identity of one process within a runtime.
///
/// Identities are deliberately independent of reusable storage slots, so a
/// stale `ThreadId` can never name a later process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProcessId(u64);

impl ProcessId {
    pub(super) fn as_u64(self) -> u64 {
        self.0
    }

    pub(super) fn from_u64(value: u64) -> Self {
        Self(value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct ProcessSlot(usize);

/// Maps stable process identities to reusable execution-storage slots.
pub(super) struct ProcessTable {
    slots: Vec<Option<Process>>,
    locations: FxHashMap<ProcessId, ProcessSlot>,
    free: Vec<ProcessSlot>,
    next_id: u64,
}

impl ProcessTable {
    pub(super) fn new() -> Self {
        Self {
            slots: Vec::new(),
            locations: FxHashMap::default(),
            free: Vec::new(),
            next_id: 0,
        }
    }

    pub(super) fn allocate(
        &mut self,
        reduction_budget: u32,
        io_action: Option<Value>,
        mask_depth: u32,
    ) -> ProcessId {
        let id = ProcessId(self.next_id);
        self.next_id = self
            .next_id
            .checked_add(1)
            .unwrap_or_else(|| solveig_base::ice!("process identity space exhausted"));
        let slot = self.free.pop().unwrap_or_else(|| {
            let slot = ProcessSlot(self.slots.len());
            self.slots.push(None);
            slot
        });
        let mut process = Process::new(id, reduction_budget);
        process.io_current = io_action;
        process.mask_depth = mask_depth;
        let destination = self
            .slots
            .get_mut(slot.0)
            .unwrap_or_else(|| solveig_base::ice!("free process slot was out of bounds"));
        if destination.replace(process).is_some() {
            solveig_base::ice!("free process slot still contained a process")
        }
        if self.locations.insert(id, slot).is_some() {
            solveig_base::ice!("monotonic process identity was already live")
        }
        id
    }

    pub(super) fn len(&self) -> usize {
        self.locations.len()
    }

    pub(super) fn contains(&self, id: ProcessId) -> bool {
        self.locations.contains_key(&id)
    }

    pub(super) fn get(&self, id: ProcessId) -> Option<&Process> {
        let slot = self.locations.get(&id)?;
        self.slots.get(slot.0)?.as_ref()
    }

    pub(super) fn get_mut(&mut self, id: ProcessId) -> Option<&mut Process> {
        let slot = *self.locations.get(&id)?;
        self.slots.get_mut(slot.0)?.as_mut()
    }

    pub(super) fn require(&self, id: ProcessId) -> &Process {
        self.get(id)
            .unwrap_or_else(|| solveig_base::ice!("unknown or active process identity"))
    }

    pub(super) fn require_mut(&mut self, id: ProcessId) -> &mut Process {
        self.get_mut(id)
            .unwrap_or_else(|| solveig_base::ice!("unknown or active process identity"))
    }

    pub(super) fn take(&mut self, id: ProcessId) -> Process {
        let Some(slot) = self.locations.get(&id).copied() else {
            solveig_base::ice!("attempted to take an unknown process")
        };
        self.slots
            .get_mut(slot.0)
            .unwrap_or_else(|| solveig_base::ice!("active process slot was out of bounds"))
            .take()
            .unwrap_or_else(|| solveig_base::ice!("attempted to take an active process twice"))
    }

    pub(super) fn restore(&mut self, process: Process) {
        let Some(slot) = self.locations.get(&process.id).copied() else {
            solveig_base::ice!("attempted to restore a retired process")
        };
        let destination = self
            .slots
            .get_mut(slot.0)
            .unwrap_or_else(|| solveig_base::ice!("inactive process slot was out of bounds"));
        if destination.replace(process).is_some() {
            solveig_base::ice!("attempted to restore over an inactive process")
        }
    }

    pub(super) fn remove(&mut self, id: ProcessId) -> Process {
        let Some(slot) = self.locations.remove(&id) else {
            solveig_base::ice!("attempted to retire an unknown process")
        };
        let process = self
            .slots
            .get_mut(slot.0)
            .unwrap_or_else(|| solveig_base::ice!("retired process slot was out of bounds"))
            .take()
            .unwrap_or_else(|| solveig_base::ice!("attempted to retire an active process"));
        self.free.push(slot);
        process
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = (ProcessId, &Process)> {
        self.slots
            .iter()
            .filter_map(Option::as_ref)
            .map(|process| (process.id, process))
    }

    pub(super) fn iter_mut(&mut self) -> impl Iterator<Item = (ProcessId, &mut Process)> {
        self.slots
            .iter_mut()
            .filter_map(Option::as_mut)
            .map(|process| (process.id, process))
    }

    pub(super) fn retained_bytes(&self) -> usize {
        let slots = self
            .slots
            .capacity()
            .saturating_mul(std::mem::size_of::<Option<Process>>());
        let locations = self.locations.capacity().saturating_mul(
            std::mem::size_of::<ProcessId>()
                .saturating_add(std::mem::size_of::<ProcessSlot>())
                .saturating_add(1),
        );
        let free = self
            .free
            .capacity()
            .saturating_mul(std::mem::size_of::<ProcessSlot>());
        self.iter().fold(
            slots.saturating_add(locations).saturating_add(free),
            |bytes, (_, process)| bytes.saturating_add(process.retained_execution_bytes()),
        )
    }

    #[cfg(test)]
    pub(super) fn slot_count(&self) -> usize {
        self.slots.len()
    }
}
