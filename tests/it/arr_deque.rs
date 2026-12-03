use crate::for_test::*;
use arr_deque::prelude::*;
use drop_tracer::prelude::*;
use std::io::{BufRead, Read, Write};
use std::mem;
use std::ops::{Deref, Index, IndexMut};
use std::rc::Rc;
use test_panic::TestPanicResult;
use test_panic::prelude::*;

#[test]
fn new() {
    let result = ts::SampleDeque::new();
    assert_eq!(result.len(), 0);
    assert_eq!(result.capacity(), ts::CAPACITY);
}

#[test]
fn is_empty() {
    when_empty();
    when_any();

    fn when_empty() {
        let target = ts::deque::empty();
        let result = target.is_empty();
        assert!(result);
    }

    fn when_any() {
        let target = ts::deque::normal();
        let result = target.is_empty();
        assert!(!result);
    }
}

#[test]
fn contains() {
    let targets = ts::deques::all_for_contains().map(Rc::new);
    let patterns = ts::deque_vs::each_contains_keys;
    for (target, key) in targets.flat_map(patterns) {
        // Arrange.
        let master = &ch::master(&target);
        // Act.
        let asis = target.contains(&key);
        let tobe = master.contains(&key);
        // Assert.
        assert_eq!(asis, tobe);
    }
}

#[test]
fn capacity() {
    let target = ts::deque::normal();
    let result = target.capacity();
    assert_eq!(result, ts::CAPACITY);
}

#[test]
fn len() {
    let target = ts::deque::normal();
    let master = ch::master(&target);
    let asis = target.len();
    let tobe = master.len();
    assert_eq!(asis, tobe);
}

#[test]
fn front() {
    for ref target in ts::deques::all() {
        // Arrange.
        let master = &ch::master(target);
        // Act.
        let asis = target.front();
        let tobe = master.front();
        // Assert.
        assert_eq!(asis, tobe);
    }
}

#[test]
fn front_mut() {
    for ref mut target in ts::deques::all() {
        // Arrange.
        let master = &mut ch::master(target);
        // Act.
        let asis = target.front_mut();
        let tobe = master.front_mut();
        // Assert.
        assert_eq!(asis, tobe);
        asis.is_some().then(|| ts::edit_ref(asis.unwrap()));
        tobe.is_some().then(|| ts::edit_ref(tobe.unwrap()));
        assert!(target.iter().eq(master.iter()));
    }
}

#[test]
fn back() {
    for ref target in ts::deques::all() {
        // Arrange.
        let master = &ch::master(target);
        // Act.
        let asis = target.back();
        let tobe = master.back();
        // Assert.
        assert_eq!(asis, tobe);
    }
}

#[test]
fn back_mut() {
    for ref mut target in ts::deques::all() {
        // Arrange.
        let master = &mut ch::master(target);
        // Act.
        let asis = target.back_mut();
        let tobe = master.back_mut();
        // Assert.
        assert_eq!(asis, tobe);
        asis.is_some().then(|| ts::edit_ref(asis.unwrap()));
        tobe.is_some().then(|| ts::edit_ref(tobe.unwrap()));
        assert!(target.iter().eq(master.iter()));
    }
}

#[test]
fn get() {
    let targets = ts::deques::all().map(Rc::new);
    let patterns = ts::deque_vs::each_indices;
    for (ref target, index) in targets.flat_map(patterns) {
        // Arrange.
        let master = ch::master(target);
        // Act.
        let asis = target.get(index);
        let tobe = master.get(index);
        // Assert.
        assert_eq!(asis, tobe);
    }
}

#[test]
fn get_mut() {
    let targets = ts::deques::all().map(Rc::new);
    let patterns = ts::deque_vs::each_indices;
    for (ref target, index) in targets.flat_map(patterns) {
        // Arrange.
        let target = &mut target.deref().clone();
        let master = &mut ch::master(&target);
        // Act.
        let asis = target.get_mut(index);
        let tobe = master.get_mut(index);
        // Assert.
        assert_eq!(asis, tobe);
    }
}

#[test]
fn as_slices() {
    for ref mut target in ts::deques::all() {
        // Arrange.
        let master = &mut ch::master(&target);
        // Act.
        let asis = target.as_slices();
        let tobe = master.as_slices();
        // Assert.
        let asis = asis.0.iter().chain(asis.1);
        let tobe = tobe.0.iter().chain(tobe.1);
        assert!(asis.eq(tobe));
    }
}

#[test]
fn as_mut_slices() {
    for ref mut target in ts::deques::all() {
        // Arrange.
        let master = &mut ch::master(&target);
        // Act.
        let asis = target.as_mut_slices();
        let tobe = master.as_mut_slices();
        // Assert.
        let asis = asis.0.iter_mut().chain(asis.1);
        let tobe = tobe.0.iter_mut().chain(tobe.1);
        assert!(asis.eq(tobe));
    }
}

#[test]
fn iter() {
    for ref target in ts::deques::all() {
        let master = &ch::master(&target);
        let asis = target.iter();
        let tobe = master.iter();
        assert!(asis.eq(tobe));
    }
}

#[test]
fn iter_mut() {
    for ref mut target in ts::deques::all() {
        let master = &mut ch::master(&target);
        let asis = target.iter_mut();
        let tobe = master.iter_mut();
        assert!(asis.eq(tobe));
    }
}

#[test]
fn range() {
    let targets = ts::deques::all_for_binary_search().map(Rc::new);
    let patterns = ts::deque_vs::each_ranges;
    for (ref target, range) in targets.flat_map(patterns) {
        // Arrange.
        let master = &ch::master(target);
        // Act.
        let asis = test_panic(|| target.range(range.clone()));
        let tobe = test_panic(|| master.range(range.clone()));
        // Assert.
        assert_eq!(asis.is_cool(), tobe.is_cool());
        assert!(asis.is_panic() || asis.cool().unwrap().eq(tobe.cool().unwrap()))
    }
}

#[test]
fn range_mut() {
    let targets = ts::deques::all_for_binary_search().map(Rc::new);
    let patterns = ts::deque_vs::each_ranges;
    for (ref target, range) in targets.flat_map(patterns) {
        // Arrange.
        let target = &mut target.deref().clone();
        let master = &mut ch::master(target);

        // Act.
        let asis = test_panic(|| target.range_mut(range.clone()));
        let tobe = test_panic(|| master.range_mut(range.clone()));

        // Assert.
        assert_eq!(asis.is_cool(), tobe.is_cool());
        assert!(asis.is_panic() || asis.cool().unwrap().eq(tobe.cool().unwrap()))
    }
}

#[test]
fn partition_point() {
    let targets = ts::deques::all_for_binary_search().map(Rc::new);
    let patterns = ts::deque_vs::each_search_keys;
    for (target, key) in targets.flat_map(patterns) {
        // Arrange.
        let master = &ch::master(&target);
        let pred = |x: &ts::Val| *x < key;
        // Act.
        let asis = target.partition_point(pred);
        let tobe = master.partition_point(pred);
        // Assert.
        assert_eq!(asis, tobe);
    }
}

#[test]
fn binary_search() {
    let targets = ts::deques::all_for_binary_search().map(Rc::new);
    let patterns = ts::deque_vs::each_search_keys;
    for (target, key) in targets.flat_map(patterns) {
        // Arrange.
        let master = &ch::master(&target);

        // Act.
        let asis = target.binary_search(&key);
        let tobe = master.binary_search(&key);

        // Assert.
        // Note: Do not use simple comparing like `assert_eqn!(asis, tobe)`.
        // Because result is ambiguous if same values exists in deque.
        assert_eq!(asis.is_ok(), tobe.is_ok());
        assert!(asis.is_err() || target[asis.unwrap()] == key);
    }
}

#[test]
fn binary_search_by() {
    let targets = ts::deques::all_for_binary_search().map(Rc::new);
    let patterns = ts::deque_vs::each_search_keys;
    for (target, key) in targets.flat_map(patterns) {
        // Arrange.
        let master = &ch::master(&target);
        let finder = |x: &ts::Val| x.cmp(&key);

        // Act.
        let asis = target.binary_search_by(finder);
        let tobe = master.binary_search_by(finder);

        // Assert.
        // Note: Do not use simple comparing like `assert_eqn!(asis, tobe)`.
        // Because result is ambiguous if same values exists in deque.
        assert_eq!(asis.is_ok(), tobe.is_ok());
        assert!(asis.is_err() || target[asis.unwrap()] == key);
    }
}

#[test]
fn binary_search_by_key() {
    let targets = ts::deques::all_for_binary_search().map(Rc::new);
    let patterns = ts::deque_vs::each_search_keys;
    for (target, key) in targets.flat_map(patterns) {
        // Arrange.
        let master = &ch::master(&target);
        let get_key = |x: &ts::Val| *x;

        // Act.
        let asis = target.binary_search_by_key(&key, get_key);
        let tobe = master.binary_search_by_key(&key, get_key);

        // Assert.
        // Note: Do not use simple comparing like `assert_eqn!(asis, tobe)`.
        // Because result is ambiguous if same values exists in deque.
        assert_eq!(asis.is_ok(), tobe.is_ok());
        assert!(asis.is_err() || target[asis.unwrap()] == key);
    }
}

#[test]
fn clear() {
    for ref mut target in ts::deques::all_with_bomb() {
        // Arrange.
        let master = &mut ch::master(&target);
        let target_tracer = &DropTracer::new();
        let master_tracer = &DropTracer::new();
        let target_tags = tu::tag_map(target.iter());
        let master_tags = tu::tag_map(master.iter());
        tu::trace_all(target.iter_mut(), target_tracer);
        tu::trace_all(master.iter_mut(), master_tracer);
        // Act.
        let asis = test_panic(|| target.clear());
        let tobe = test_panic(|| master.clear());
        // Assert.
        assert_eq!(asis, tobe);
        assert!(target.iter().eq(master.iter()));
        assert!(tu::eq_logs(
            &target_tracer,
            &master_tracer,
            &target_tags,
            &master_tags
        ));
    }
}

#[test]
fn pop_front() {
    for ref mut target in ts::deques::all_of() {
        // Arrange.
        let master = &mut ch::master(&target);
        let target_tracer = &DropTracer::new();
        let master_tracer = &DropTracer::new();
        let target_tags = tu::tag_map(target.iter());
        let master_tags = tu::tag_map(master.iter());
        tu::trace_all(target.iter_mut(), target_tracer);
        tu::trace_all(master.iter_mut(), master_tracer);

        // Act.
        let asis = target.pop_front();
        let tobe = master.pop_front();

        // Assert result.
        assert_eq!(asis, tobe);
        assert!(target.iter().eq(master.iter()));
        assert_eq!(target_tracer.living_count(), master_tracer.living_count());

        // Assert return value dropping.
        mem::drop((asis, tobe));
        assert!(tu::eq_logs(
            &target_tracer,
            &master_tracer,
            &target_tags,
            &master_tags
        ));
    }
}

#[test]
fn pop_back() {
    for ref mut target in ts::deques::all_of() {
        // Arrange.
        let master = &mut ch::master(&target);
        let target_tracer = &DropTracer::new();
        let master_tracer = &DropTracer::new();
        let target_tags = tu::tag_map(target.iter());
        let master_tags = tu::tag_map(master.iter());
        tu::trace_all(target.iter_mut(), target_tracer);
        tu::trace_all(master.iter_mut(), master_tracer);

        // Act.
        let tobe = master.pop_back();
        let asis = target.pop_back();

        // Assert result.
        assert_eq!(asis, tobe);
        assert!(target.iter().eq(master.iter()));
        assert_eq!(target_tracer.living_count(), master_tracer.living_count());

        // Assert return value dropping.
        mem::drop((asis, tobe));
        assert!(tu::eq_logs(
            &target_tracer,
            &master_tracer,
            &target_tags,
            &master_tags
        ));
    }
}

#[test]
fn pop_front_if() {
    let targets = ts::deques::all_of().map(Rc::new);
    let patterns = ts::deque_vs::each_predicates_mut;
    for (ref target, predicate) in targets.flat_map(patterns) {
        // Arrange.
        let target = &mut target.deref().clone();
        let master = &mut ch::master(&target);
        let target_tracer = &DropTracer::new();
        let master_tracer = &DropTracer::new();
        let target_tags = tu::tag_map(target.iter());
        let master_tags = tu::tag_map(master.iter());
        tu::trace_all(target.iter_mut(), target_tracer);
        tu::trace_all(master.iter_mut(), master_tracer);

        // Act.
        let asis = target.pop_front_if(|x| predicate(x));
        let tobe = master.pop_front_if(|x| predicate(x));

        // Assert result.
        assert_eq!(asis, tobe);
        assert!(target.iter().eq(master.iter()));
        assert_eq!(target_tracer.living_count(), master_tracer.living_count());

        // Assert return value dropping.
        mem::drop((asis, tobe));
        assert!(tu::eq_logs(
            &target_tracer,
            &master_tracer,
            &target_tags,
            &master_tags
        ));
    }
}

#[test]
fn pop_back_if() {
    let targets = ts::deques::all_of().map(Rc::new);
    let patterns = ts::deque_vs::each_predicates_mut;
    for (ref target, predicate) in targets.flat_map(patterns) {
        // Arrange.
        let target = &mut target.deref().clone();
        let master = &mut ch::master(&target);
        let target_tracer = &DropTracer::new();
        let master_tracer = &DropTracer::new();
        let target_tags = tu::tag_map(target.iter());
        let master_tags = tu::tag_map(master.iter());
        tu::trace_all(target.iter_mut(), target_tracer);
        tu::trace_all(master.iter_mut(), master_tracer);

        // Act.
        let asis = target.pop_back_if(|x| predicate(x));
        let tobe = master.pop_back_if(|x| predicate(x));

        // Assert result.
        assert_eq!(asis, tobe);
        assert!(target.iter().eq(master.iter()));
        assert_eq!(target_tracer.living_count(), master_tracer.living_count());

        // Assert return value dropping.
        mem::drop((asis, tobe));
        assert!(tu::eq_logs(
            &target_tracer,
            &master_tracer,
            &target_tags,
            &master_tags
        ));
    }
}

#[test]
fn push_front() {
    when_normal();
    when_capacity_over();

    fn when_normal() {
        for ref mut target in ts::deques::looses() {
            // Arrange.
            let master = &mut ch::master(&target);
            let value = ts::VAL;
            // Act.
            let asis = target.push_front(value);
            let tobe = master.push_front(value);
            // Assert.
            assert_eq!(asis, tobe);
            assert!(target.iter().eq(master.iter()));
        }
    }

    fn when_capacity_over() {
        for ref mut target in ts::deques::fulls() {
            let result = test_panic(|| target.push_front(ts::VAL));
            assert!(result.is_panic());
        }
    }
}

#[test]
fn push_front_mut() {
    when_normal();
    when_capacity_over();

    fn when_normal() {
        for ref mut target in ts::deques::looses() {
            // Arrange.
            let master = &mut ch::master(&target);
            let value = ts::VAL;
            // Act.
            let asis = target.push_front_mut(value);
            let tobe = master.push_front_mut(value);
            // Assert.
            assert_eq!(asis, tobe);
            ts::edit_ref(asis);
            ts::edit_ref(tobe);
            assert!(target.iter().eq(master.iter()));
        }
    }

    fn when_capacity_over() {
        for ref mut target in ts::deques::fulls() {
            let result = test_panic(|| target.push_front_mut(ts::VAL));
            assert!(result.is_panic());
        }
    }
}

#[test]
fn push_back() {
    when_normal();
    when_capacity_over();

    fn when_normal() {
        for ref mut target in ts::deques::looses() {
            // Arrange.
            let master = &mut ch::master(&target);
            // Act.
            let asis = target.push_back(ts::VAL);
            let tobe = master.push_back(ts::VAL);
            // Assert.
            assert_eq!(asis, tobe);
            assert!(target.iter().eq(master.iter()));
        }
    }

    fn when_capacity_over() {
        for ref mut target in ts::deques::fulls() {
            let result = test_panic(|| target.push_back(ts::VAL));
            assert!(result.is_panic());
        }
    }
}

#[test]
fn push_back_mut() {
    when_normal();
    when_capacity_over();

    fn when_normal() {
        for ref mut target in ts::deques::looses() {
            // Arrange.
            let master = &mut ch::master(&target);
            // Act.
            let asis = target.push_back_mut(ts::VAL);
            let tobe = master.push_back_mut(ts::VAL);
            // Assert.
            assert_eq!(asis, tobe);
            ts::edit_ref(asis);
            ts::edit_ref(tobe);
            assert!(target.iter().eq(master.iter()));
        }
    }

    fn when_capacity_over() {
        for ref mut target in ts::deques::fulls() {
            let result = test_panic(|| target.push_back_mut(ts::VAL));
            assert!(result.is_panic());
        }
    }
}

#[test]
fn remove() {
    let targets = ts::deques::all_of().map(Rc::new);
    let patterns = ts::deque_vs::each_indices;
    for (ref target, index) in targets.flat_map(patterns) {
        // Arrange.
        let target = &mut target.deref().clone();
        let master = &mut ch::master(&target);
        let target_tracer = &DropTracer::new();
        let master_tracer = &DropTracer::new();
        let target_tags = tu::tag_map(target.iter());
        let master_tags = tu::tag_map(master.iter());
        tu::trace_all(target.iter_mut(), target_tracer);
        tu::trace_all(master.iter_mut(), master_tracer);

        // Act.
        let tobe = master.remove(index);
        let asis = target.remove(index);

        // Assert result.
        assert_eq!(asis, tobe);
        assert!(target.iter().eq(master.iter()));
        assert_eq!(target_tracer.living_count(), master_tracer.living_count());

        // Assert return value dropping.
        mem::drop((asis, tobe));
        assert!(tu::eq_logs(
            &target_tracer,
            &master_tracer,
            &target_tags,
            &master_tags
        ));
    }
}

#[test]
fn insert_xxx() {
    when_normal();
    when_capacity_over();

    fn when_normal() {
        let targets = ts::deques::looses().map(Rc::new);
        let patterns = ts::deque_vs::each_indices;
        for (ref target, index) in targets.flat_map(patterns) {
            // Arrange.
            let target = &mut target.deref().clone();
            let master = &mut ch::master(&target);
            // Act.
            let asis = test_panic(|| target.insert_mut(index, ts::VAL));
            let tobe = test_panic(|| master.insert_mut(index, ts::VAL));
            // Assert.
            assert_eqn!(asis, tobe);
            asis.is_cool().then(|| ts::edit_ref(asis.cool().unwrap()));
            tobe.is_cool().then(|| ts::edit_ref(tobe.cool().unwrap()));
            assert!(target.iter().eq(master.iter()));
        }
    }

    fn when_capacity_over() {
        for ref mut target in ts::deques::fulls() {
            let result = test_panic(|| target.insert(0, ts::VAL));
            assert!(result.is_panic());
        }
    }
}

#[test]
fn swap() {
    let targets = ts::deques::looses().map(Rc::new);
    let patterns = ts::deque_vs::each_index_pairs;
    for (ref target, i, j) in targets.flat_map(patterns) {
        // Arrange.
        let target = &mut target.deref().clone();
        let master = &mut ch::master(&target);
        // Act.
        let asis = test_panic(|| target.swap(i, j));
        let tobe = test_panic(|| master.swap(i, j));
        // Assert.
        assert_eqn!(asis, tobe);
        assert!(target.iter().eq(master.iter()));
    }
}

#[test]
fn swap_remove_front() {
    let targets = ts::deques::all_of().map(Rc::new);
    let patterns = ts::deque_vs::each_indices;
    for (ref target, index) in targets.flat_map(patterns) {
        // Arrange.
        let target = &mut target.deref().clone();
        let master = &mut ch::master(&target);
        let target_tracer = &DropTracer::new();
        let master_tracer = &DropTracer::new();
        let target_tags = tu::tag_map(target.iter());
        let master_tags = tu::tag_map(master.iter());
        tu::trace_all(target.iter_mut(), target_tracer);
        tu::trace_all(master.iter_mut(), master_tracer);

        // Act.
        let asis = target.swap_remove_front(index);
        let tobe = master.swap_remove_front(index);

        // Assert result.
        assert_eq!(asis, tobe);
        assert!(target.iter().eq(master.iter()));
        assert_eq!(target_tracer.living_count(), master_tracer.living_count());

        // Assert return value dropping.
        mem::drop((asis, tobe));
        assert!(tu::eq_logs(
            &target_tracer,
            &master_tracer,
            &target_tags,
            &master_tags
        ));
    }
}

#[test]
fn swap_remove_back() {
    let targets = ts::deques::all_of().map(Rc::new);
    let patterns = ts::deque_vs::each_indices;
    for (ref target, index) in targets.flat_map(patterns) {
        // Arrange.
        let target = &mut target.deref().clone();
        let master = &mut ch::master(&target);
        let target_tracer = &DropTracer::new();
        let master_tracer = &DropTracer::new();
        let target_tags = tu::tag_map(target.iter());
        let master_tags = tu::tag_map(master.iter());
        tu::trace_all(target.iter_mut(), target_tracer);
        tu::trace_all(master.iter_mut(), master_tracer);

        // Act.
        let asis = target.swap_remove_back(index);
        let tobe = master.swap_remove_back(index);

        // Assert result.
        assert_eq!(asis, tobe);
        assert!(target.iter().eq(master.iter()));
        assert_eq!(target_tracer.living_count(), master_tracer.living_count());

        // Assert return value dropping.
        mem::drop((asis, tobe));
        assert!(tu::eq_logs(
            &target_tracer,
            &master_tracer,
            &target_tags,
            &master_tags
        ));
    }
}

#[test]
fn rotate_left() {
    let targets = ts::deques::all().map(Rc::new);
    let patterns = ts::deque_vs::each_indices;
    for (ref target, index) in targets.flat_map(patterns) {
        // Arrange.
        let target = &mut target.deref().clone();
        let master = &mut ch::master(target);
        // Act.
        let asis = test_panic(|| target.rotate_left(index));
        let tobe = test_panic(|| master.rotate_left(index));
        // Assert.
        assert_eqn!(asis, tobe);
        assert!(target.iter().eq(master.iter()));
    }
}

#[test]
fn rotate_right() {
    let targets = ts::deques::all().map(Rc::new);
    let patterns = ts::deque_vs::each_indices;
    for (ref target, index) in targets.flat_map(patterns) {
        // Arrange.
        let target = &mut target.deref().clone();
        let master = &mut ch::master(target);
        // Act.
        let asis = test_panic(|| target.rotate_right(index));
        let tobe = test_panic(|| master.rotate_right(index));
        // Assert.
        assert_eqn!(asis, tobe);
        assert!(target.iter().eq(master.iter()));
    }
}

#[test]
fn truncate() {
    let targets = ts::deques::all_of().map(Rc::new);
    let patterns = ts::deque_vs::each_indices;
    for (ref target, len) in targets.flat_map(patterns) {
        // Arrange.
        let target = &mut target.deref().clone();
        let master = &mut ch::master(target);
        let target_tracer = &DropTracer::new();
        let master_tracer = &DropTracer::new();
        let target_tags = tu::tag_map(target.iter());
        let master_tags = tu::tag_map(master.iter());
        tu::trace_all(target.iter_mut(), target_tracer);
        tu::trace_all(master.iter_mut(), master_tracer);
        // Act.
        target.truncate(len);
        master.truncate(len);
        // Assert.
        assert!(target.iter().eq(master.iter()));
        assert!(tu::eq_logs(
            &target_tracer,
            &master_tracer,
            &target_tags,
            &master_tags
        ));
    }
}

#[test]
fn retain_back() {
    let targets = ts::deques::all_of().map(Rc::new);
    let patterns = ts::deque_vs::each_indices;
    for (ref target, len) in targets.flat_map(patterns) {
        // Arrange.
        let target = &mut target.deref().clone();
        let master = &mut ch::master(target);
        let target_tracer = &DropTracer::new();
        let master_tracer = &DropTracer::new();
        let target_tags = tu::tag_map(target.iter());
        let master_tags = tu::tag_map(master.iter());
        tu::trace_all(target.iter_mut(), target_tracer);
        tu::trace_all(master.iter_mut(), master_tracer);
        // Act.
        target.retain_back(len);
        master.retain_back(len);
        // Assert.
        assert!(target.iter().eq(master.iter()));
        assert!(tu::eq_logs(
            &target_tracer,
            &master_tracer,
            &target_tags,
            &master_tags
        ));
    }
}

#[test]
fn split_off() {
    let targets = ts::deques::all().map(Rc::new);
    let patterns = ts::deque_vs::each_indices;
    for (ref target, index) in targets.flat_map(patterns) {
        // Arrange.
        let target = &mut target.deref().clone();
        let master = &mut ch::master(target);
        // Act.
        let asis = test_panic(|| target.split_off(index));
        let tobe = test_panic(|| master.split_off(index));
        // Assert.
        assert_eq!(asis.is_cool(), tobe.is_cool());
        assert!(target.iter().eq(master.iter()));
        assert!(asis.is_panic() || asis.cool().unwrap().iter().eq(tobe.cool().unwrap().iter()));
    }
}

#[test]
fn append() {
    when_normal();
    when_capacity_over();

    fn when_normal() {
        let args = ts::deque_pairs::all_for_append_normal();
        for [ref mut target, ref mut other] in args {
            // Arrange.
            let master = &mut ch::master(target);
            let master_other = &mut ch::master(other);
            // Act.
            target.append(other);
            master.append(master_other);
            // Assert.
            assert!(target.iter().eq(master.iter()));
        }
    }

    fn when_capacity_over() {
        let args = ts::deque_pairs::all_for_append_overflow();
        for [ref mut target, ref mut other] in args {
            // Arrange.
            let memo = &target.clone();
            // Act.
            let result = test_panic(|| target.append(other));
            // Assert.
            assert!(result.is_panic());
            assert!((*target).eq(memo));
        }
    }
}

#[test]
fn resize() {
    when_normal();
    when_capacity_over();

    fn when_normal() {
        let targets = ts::deques::all_with_bomb().map(Rc::new);
        let patterns = ts::deque_vs::each_indices_more;
        for (ref target, len) in targets.flat_map(patterns) {
            // Arrange.
            let target = &mut target.deref().clone();
            let master = &mut ch::master(&target);
            let target_tracer = &DropTracer::new();
            let master_tracer = &DropTracer::new();
            let target_tags = tu::tag_map(target.iter());
            let master_tags = tu::tag_map(master.iter());
            // Act.
            let asis = test_panic(|| target.resize(len, ts::TraceValNt::new(ts::VAL)));
            let tobe = test_panic(|| master.resize(len, ts::TraceValNt::new(ts::VAL)));
            // Assert.
            assert_eq!(asis, tobe);
            assert!(target.iter().eq(master.iter()));
            assert!(tu::eq_logs(
                &target_tracer,
                &master_tracer,
                &target_tags,
                &master_tags
            ));
        }
    }

    fn when_capacity_over() {
        let target = &mut ts::deque::normal();
        let len = target.capacity() + 1;
        let result = test_panic(|| target.resize(len, ts::VAL));
        assert!(result.is_panic());
    }
}

#[test]
fn resize_with() {
    when_normal();
    when_capacity_over();

    fn when_normal() {
        let targets = ts::deques::all_with_bomb().map(Rc::new);
        let patterns = ts::deque_vs::each_indices_more;
        for (ref target, len) in targets.flat_map(patterns) {
            // Arrange.
            let target = &mut target.deref().clone();
            let master = &mut ch::master(target);
            let target_tracer = &DropTracer::new();
            let master_tracer = &DropTracer::new();
            let target_tags = tu::tag_map(target.iter());
            let master_tags = tu::tag_map(master.iter());
            // Act.
            let asis = test_panic(|| target.resize_with(len, || ts::TraceValNt::new(ts::VAL)));
            let tobe = test_panic(|| master.resize_with(len, || ts::TraceValNt::new(ts::VAL)));
            // Assert.
            assert_eq!(asis, tobe);
            assert!(target.iter().eq(master.iter()));
            assert!(tu::eq_logs(
                &target_tracer,
                &master_tracer,
                &target_tags,
                &master_tags
            ));
        }
    }

    fn when_capacity_over() {
        let target = &mut ts::deque::normal();
        let len = target.capacity() + 1;
        let result = test_panic(|| target.resize_with(len, || ts::VAL));
        assert!(result.is_panic());
    }
}

#[test]
fn retain_xxx() {
    let targets = ts::deques::all_with_bomb().map(Rc::new);
    let patterns = ts::deque_vs::each_predicates;
    for (ref target, f) in targets.flat_map(patterns) {
        // Arrange.
        let target = &mut target.deref().clone();
        let master = &mut ch::master(target);
        let target_tracer = &DropTracer::new();
        let master_tracer = &DropTracer::new();
        let target_tags = tu::tag_map(target.iter());
        let master_tags = tu::tag_map(master.iter());
        // Act.
        let asis = test_panic(|| target.retain(|x| f(x)));
        let tobe = test_panic(|| master.retain(|x| f(x)));
        // Assert.
        assert_eq!(asis, tobe);
        assert!(target.iter().eq(master.iter()));
        assert!(tu::eq_logs(
            &target_tracer,
            &master_tracer,
            &target_tags,
            &master_tags
        ));
    }
}

#[test]
fn drain() {
    let targets = ts::deques::all().map(Rc::new);
    let patterns = ts::deque_vs::each_ranges;
    for (ref target, range) in targets.flat_map(patterns) {
        // Arrange.
        let target = &mut target.deref().clone();
        let master = &mut ch::master(target);

        // Act.
        let asis = test_panic(|| target.drain(range.clone()));
        let tobe = test_panic(|| master.drain(range.clone()));

        // Assert return values to be equal.
        assert!(match asis {
            TestPanicResult::Cool(_) => {
                let asis = asis.cool().unwrap();
                let tobe = tobe.cool().unwrap();
                asis.eq(tobe)
            }
            TestPanicResult::Panic(_) => {
                mem::drop((asis, tobe));
                true
            }
        });

        // Assert deques to be equal.
        assert!(target.iter().eq(master.iter()));
    }
}

#[test]
fn make_contiguous() {
    for ref mut target in ts::deques::all() {
        // Arrange.
        let old = target.clone();

        // Act.
        let result = target.make_contiguous();

        // Assert result values.
        assert!(result.iter().eq(old.iter()));

        // Assert result and target are the same about mutability.
        let edit = |x: ts::Val| x.wrapping_add(1);
        result.iter_mut().for_each(|x| *x = edit(*x));
        assert!(target.iter().cloned().eq(old.iter().map(|x| edit(*x))));

        // Assert side effects to slice of target.
        assert_eq!(target.as_slices().0.len(), old.len());
        assert_eq!(target.as_slices().1.len(), 0);
    }
}

#[test]
fn adjust_ring_start() {
    when_normal();
    when_capacity_over();

    fn when_normal() {
        let targets = ts::deques::all().map(Rc::new);
        let patterns = ts::deque_vs::each_ring_starts;
        for (ref target, position) in targets.flat_map(patterns) {
            // Arrange.
            let target = &mut target.deref().clone();
            let saved = target.clone();
            // Act.
            target.adjust_ring_start(position);
            // Assert.
            let fst_max = target.capacity() - position;
            let fst_len = target.len().min(fst_max);
            let snd_len = target.len() - fst_len;
            let old_vals = <[_; 2]>::from(saved.as_slices()).into_iter().flatten();
            let new_vals = <[_; 2]>::from(target.as_slices()).into_iter().flatten();
            assert_eq!(target.as_slices().0.len(), fst_len);
            assert_eq!(target.as_slices().1.len(), snd_len);
            assert!(old_vals.eq(new_vals));
        }
    }

    fn when_capacity_over() {
        let target = &mut ts::deque::normal();
        let result = test_panic(|| target.adjust_ring_start(target.capacity()));
        assert!(result.is_panic());
    }
}

#[test]
fn clone() {
    when_normal();
    when_cannot_bit_copy();

    fn when_normal() {
        for target in ts::deques::all() {
            let result = target.clone();
            assert_eq!(result, target);
        }
    }

    fn when_cannot_bit_copy() {
        // Arrange.
        let target = &mut ts::deque::empty_of();
        let value = Rc::new(ts::VAL);
        target.push_back(value.clone());
        // Act.
        let _result = target.clone();
        // Assert.
        assert_eq!(Rc::strong_count(&value), 3);
    }
}

#[test]
fn fmt() {
    for ref target in ts::deques::all() {
        // Arrange.
        let master = ch::master(target);
        // Act.
        let asis = format!("{target:?}");
        let tobe = format!("{master:?}");
        // Assert.
        assert_eq!(asis, tobe);
    }
}

#[test]
fn default() {
    let result = ts::SampleDeque::default();
    assert_eq!(result.len(), 0);
    assert_eq!(result.capacity(), ts::CAPACITY);
}

#[test]
fn drop() {
    for target in ts::deques::all_of::<ts::TraceValNt<ts::Val>>() {
        // Arrange.
        let master = ch::master(&target);
        let target_tracer = &DropTracer::new();
        let master_tracer = &DropTracer::new();
        let target_tags = tu::tag_map(target.iter());
        let master_tags = tu::tag_map(master.iter());
        // Act.
        mem::drop(target);
        mem::drop(master);
        // Assert.
        assert!(tu::eq_logs(
            &target_tracer,
            &master_tracer,
            &target_tags,
            &master_tags
        ));
    }
}

#[test]
fn extend() {
    when_vals_normal();
    when_refs_normal();
    when_vals_capacity_over();
    when_refs_capacity_over();

    fn when_vals_normal() {
        // Arrange.
        let target = &mut ts::deque::normal();
        let master = &mut ch::master(&target);
        let len = (target.capacity() - target.len()) / 2;
        let vec = tu::random_vec::<ts::Val>(len);
        // Act.
        target.extend(vec.clone());
        master.extend(vec.clone());
        // Assert.
        assert!(target.iter().eq(master.iter()));
    }

    fn when_refs_normal() {
        // Arrange.
        let target = &mut ts::deque::normal();
        let master = &mut ch::master(&target);
        let len = (target.capacity() - target.len()) / 2;
        let vec = tu::random_vec::<ts::Val>(len);
        // Act.
        target.extend(vec.iter());
        master.extend(vec.iter());
        // Assert.
        assert!(target.iter().eq(master.iter()));
    }

    fn when_vals_capacity_over() {
        // Arrange.
        let target = &mut ts::deque::normal();
        let len = target.capacity() - target.len() + 1;
        let vec = tu::random_vec::<ts::Val>(len);
        // Act.
        let result = test_panic(|| target.extend(vec));
        // Assert.
        assert!(result.is_panic());
    }

    fn when_refs_capacity_over() {
        // Arrange.
        let target = &mut ts::deque::normal();
        let len = target.capacity() - target.len() + 1;
        let vec = tu::random_vec::<ts::Val>(len);
        // Act.
        let result = test_panic(|| target.extend(vec.iter()));
        // Assert.
        assert!(result.is_panic());
    }
}

#[test]
fn from() {
    when_from_arr_normal();
    when_from_vec_normal();
    when_from_arr_capacity_over();
    when_from_vec_capacity_over();
    when_to_vec();

    fn when_from_arr_normal() {
        // Arrange.
        const LEN: usize = ts::CAPACITY / 2;
        let vec = tu::random_vec(LEN);
        let arr = <[_; LEN]>::try_from(vec).unwrap();
        // Act.
        let result = ts::SampleDeque::from(arr.clone());
        // Assert.
        assert!(result.iter().eq(arr.iter()));
    }

    fn when_from_vec_normal() {
        // Arrange.
        let len = ts::CAPACITY / 2;
        let vec = tu::random_vec(len);
        // Act.
        let result = ts::SampleDeque::from(vec.clone());
        // Assert.
        assert!(result.iter().eq(vec.iter()));
    }

    fn when_from_arr_capacity_over() {
        // Arrange.
        const LEN: usize = ts::CAPACITY + 1;
        let vec = tu::random_vec(LEN);
        let arr = <[_; LEN]>::try_from(vec).unwrap();
        // Act.
        let result = test_panic(|| ts::SampleDeque::from(arr.clone()));
        // Assert.
        assert!(result.is_panic());
    }

    fn when_from_vec_capacity_over() {
        // Arrange.
        let len = ts::CAPACITY + 1;
        let vec = tu::random_vec(len);
        // Act.
        let result = test_panic(|| ts::SampleDeque::from(vec.clone()));
        // Assert.
        assert!(result.is_panic());
    }

    fn when_to_vec() {
        // Arrange.
        let target = ts::deque::normal();
        // Act.
        let result = Vec::from(target.clone());
        // Assert.
        assert!(result.iter().eq(target.iter()));
    }
}

#[test]
fn from_iter() {
    when_normal();
    when_capacity_over();

    fn when_normal() {
        // Arrange.
        let len = ts::CAPACITY / 2;
        let items = tu::random_vec(len);
        // Act.
        let result = ts::SampleDeque::from_iter(items.clone());
        // Assert.
        assert!(result.iter().eq(items.iter()));
    }

    fn when_capacity_over() {
        // Arrange.
        let len = ts::CAPACITY + 1;
        let items = tu::random_vec(len);
        // Act.
        let result = test_panic(|| {
            ts::SampleDeque::from_iter(items.clone());
        });
        // Assert.
        assert!(result.is_panic());
    }
}

#[test]
fn hash() {
    for [x, y] in ts::deque_pairs::all_for_cmp_normal() {
        let result_x = tu::hash(&x);
        let result_y = tu::hash(&y);
        assert!(x != y || result_x == result_y);
    }
}

#[test]
fn index() {
    let targets = ts::deques::all().map(Rc::new);
    let patterns = ts::deque_vs::each_indices;
    for (ref target, index) in targets.flat_map(patterns) {
        // Arrange.
        let target = target.deref();
        let master = &ch::master(&target);
        // Act.
        let asis = test_panic(|| Index::index(target, index));
        let tobe = test_panic(|| Index::index(master, index));
        // Assert.
        assert_eqn!(asis, tobe);
    }
}

#[test]
fn index_mut() {
    let targets = ts::deques::all().map(Rc::new);
    let patterns = ts::deque_vs::each_indices;
    for (ref target, index) in targets.flat_map(patterns) {
        // Arrange.
        let target = &mut target.deref().clone();
        let master = &mut ch::master(&target);
        // Act.
        let asis = test_panic(|| IndexMut::index_mut(target, index));
        let tobe = test_panic(|| IndexMut::index_mut(master, index));
        // Assert.
        assert_eqn!(asis, tobe);
    }
}

#[test]
fn into_iter() {
    when_val();
    when_ref();
    when_mut();

    fn when_val() {
        for target in ts::deques::all() {
            let master = ch::master(&target);
            let asis = target.into_iter();
            let tobe = master.into_iter();
            assert!(asis.eq(tobe));
        }
    }

    fn when_ref() {
        for ref target in ts::deques::all() {
            let master = &ch::master(target);
            let asis = target.into_iter();
            let tobe = master.into_iter();
            assert!(asis.eq(tobe));
        }
    }

    fn when_mut() {
        for ref mut target in ts::deques::all() {
            let master = &mut ch::master(target);
            let asis = target.into_iter();
            let tobe = master.into_iter();
            assert!(asis.eq(tobe));
        }
    }
}

#[test]
fn cmp() {
    for [target1, target2] in ts::deque_pairs::all_for_cmp_normal() {
        let [master1, master2] = [ch::master(&target1), ch::master(&target2)];
        let asis = target1.cmp(&target2);
        let tobe = master1.cmp(&master2);
        assert_eq!(asis, tobe);
    }
}

#[test]
fn eq() {
    when_normal();
    when_vec();
    when_slice_ref();
    when_slice_mut();
    when_arr();
    when_arr_ref();
    when_arr_mut();

    fn when_normal() {
        for [target1, target2] in ts::deque_pairs::all_for_cmp_normal() {
            let [master1, master2] = [ch::master(&target1), ch::master(&target2)];
            let asis = target1.eq(&target2);
            let tobe = master1.eq(&master2);
            assert_eq!(asis, tobe);
        }
    }

    fn when_vec() {
        for [target, other] in ts::deque_pairs::all_for_cmp_normal() {
            let master = ch::master(&target);
            let asis = target.eq(&Vec::from_iter(other.iter().cloned()));
            let tobe = master.eq(&Vec::from_iter(other.iter().cloned()));
            assert_eq!(asis, tobe);
        }
    }

    fn when_slice_ref() {
        for [target, other] in ts::deque_pairs::all_for_cmp_normal() {
            let master = ch::master(&target);
            let asis = target.eq(&Vec::from_iter(other.iter().cloned()).as_slice());
            let tobe = master.eq(&Vec::from_iter(other.iter().cloned()).as_slice());
            assert_eq!(asis, tobe);
        }
    }

    fn when_slice_mut() {
        for [target, other] in ts::deque_pairs::all_for_cmp_normal() {
            let master = ch::master(&target);
            let asis = target.eq(&Vec::from_iter(other.iter().cloned()).as_mut_slice());
            let tobe = master.eq(&Vec::from_iter(other.iter().cloned()).as_mut_slice());
            assert_eq!(asis, tobe);
        }
    }

    fn when_arr() {
        for [target, other] in ts::deque_pairs::all_for_cmp_normal() {
            let master = ch::master(&target);
            let asis = target.eq(&tu::to_array::<_, { ts::NORMAL_LEN }>(other.clone()));
            let tobe = master.eq(&tu::to_array::<_, { ts::NORMAL_LEN }>(other.clone()));
            assert_eq!(asis, tobe);
        }
    }

    fn when_arr_ref() {
        for [target, other] in ts::deque_pairs::all_for_cmp_normal() {
            let master = ch::master(&target);
            let asis = target.eq(&&tu::to_array::<_, { ts::NORMAL_LEN }>(other.clone()));
            let tobe = master.eq(&&tu::to_array::<_, { ts::NORMAL_LEN }>(other.clone()));
            assert_eq!(asis, tobe);
        }
    }

    fn when_arr_mut() {
        for [target, other] in ts::deque_pairs::all_for_cmp_normal() {
            let master = ch::master(&target);
            let asis = target.eq(&&mut tu::to_array::<_, { ts::NORMAL_LEN }>(other.clone()));
            let tobe = master.eq(&&mut tu::to_array::<_, { ts::NORMAL_LEN }>(other.clone()));
            assert_eq!(asis, tobe);
        }
    }
}

#[test]
fn partial_cmp() {
    for [target, other] in ts::deque_pairs::all_for_cmp_float() {
        // Act.
        let result = target.partial_cmp(&other);
        // Assert.
        let target_iter = target.iter();
        let other_iter = other.iter();
        assert_eq!(result, target_iter.partial_cmp(other_iter));
    }
}

#[test]
fn read() {
    // Note: The test approach comparing against the master cannot be used.
    // This is because the amount of data read by `VecDeque::read` depends
    // on the buffer split position, which allows for some flexibility.
    // As a result, comparing the results becomes unreliable.
    let targets = ts::deques::all_of().map(Rc::new);
    let patterns = ts::deque_vs::each_indices;
    for (ref target, buf_len) in targets.flat_map(patterns) {
        // Arrange.
        let target = &mut target.deref().clone();
        let buf = &mut tu::buf(buf_len);
        let to_read = Vec::from_iter(target.as_slices().0.iter().cloned());
        // Act.
        let result = target.read(buf);
        // Assert success.
        assert!(result.as_ref().is_ok());
        // Assert reading contents.
        let read_cnt = result.unwrap();
        assert_eq!(read_cnt, to_read.len().min(buf_len));
        assert_eq!(buf[0..read_cnt], to_read[0..read_cnt]);
    }
}

#[test]
fn write() {
    when_normal();
    when_capacity_over();

    fn when_normal() {
        let targets = ts::deques::all_of().map(Rc::new);
        let patterns = ts::deque_vs::each_indices;
        let cond = |x: &(Rc<ArrDeque<u8, 30>>, usize)| x.0.len() + x.1 <= x.0.capacity();
        for (ref target, buf_len) in targets.flat_map(patterns).filter(cond) {
            // Arrange.
            let target = &mut target.deref().clone();
            let master = &mut ch::master(&target);
            let buf = &tu::random_vec(buf_len);
            // Act.
            let asis = test_panic(|| target.write(buf));
            let tobe = test_panic(|| master.write(buf));
            // Assert.
            assert_eq!(asis.is_cool(), tobe.is_cool());
            assert!(target.iter().eq(master.iter()));
        }
    }

    fn when_capacity_over() {
        let targets = ts::deques::all_of().map(Rc::new);
        let patterns = ts::deque_vs::each_indices;
        let cond = |x: &(Rc<ArrDeque<u8, 30>>, usize)| x.0.len() + x.1 > x.0.capacity();
        for (ref target, buf_len) in targets.flat_map(patterns).filter(cond) {
            // Arrange.
            let target = &mut target.deref().clone();
            let memo = target.clone();
            let buf = &tu::random_vec(buf_len);
            // Act.
            let result = test_panic(|| target.write(buf));
            // Assert.
            assert!(result.is_panic());
            assert!(target.iter().eq(memo.iter()))
        }
    }
}

#[test]
fn flush() {
    let target = &mut ts::deque::normal_byte();
    let result = target.flush();
    assert!(result.is_ok());
}

#[test]
fn fill_buf() {
    // Note: The test approach comparing against the master cannot be used.
    // This is because the amount of data read by `VecDeque::read` depends
    // on the buffer split position, which allows for some flexibility.
    // As a result, comparing the results becomes unreliable.
    for ref mut target in ts::deques::all_of() {
        // Arrange.
        let to_read = Vec::from_iter(target.as_slices().0.iter().cloned());
        // Act.
        let result = target.fill_buf();
        // Assert.
        assert!(result.as_ref().is_ok());
        assert_eq!(result.unwrap(), to_read);
    }
}

#[test]
fn consume() {
    let targets = ts::deques::all_of().map(Rc::new);
    let patterns = ts::deque_vs::each_indices_more;
    for (ref target, amt) in targets.flat_map(patterns) {
        // Arrange.
        let target = &mut target.deref().clone();
        let master = &mut ch::master(&target);
        // Act.
        let asis = test_panic(|| target.consume(amt));
        let tobe = test_panic(|| master.consume(amt));
        // Assert.
        assert_eqn!(asis, tobe);
        assert!(target.iter().eq(master.iter()));
    }
}
