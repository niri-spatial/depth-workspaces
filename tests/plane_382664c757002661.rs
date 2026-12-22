#[path = "../src/utils/id.rs"]
pub mod id;
pub mod utils {
    pub use crate::id;
}
#[path = "../src/layout/plane.rs"]
mod plane;

use plane::{PlaneId, WorkspacePlane, WorkspacePlanes};

#[test]
fn extracting_empty_planes_selects_next_and_preserves_windows_on_round_trip() {
    let a = PlaneId::new(11);
    let b = PlaneId::new(13);
    let c = PlaneId::new(14);
    let empty = |id| WorkspacePlane::new(PlaneId::new(id), vec![vec![]], 0).unwrap();
    let mut planes = WorkspacePlanes::from_planes(
        vec![
            empty(10),
            WorkspacePlane::new(a, vec![vec![1, 2], vec![3]], 1).unwrap(),
            empty(12),
            WorkspacePlane::new(b, vec![vec![4], vec![5, 6]], 0).unwrap(),
            WorkspacePlane::new(c, vec![vec![7], vec![8]], 1).unwrap(),
            empty(15),
        ],
        2,
    )
    .unwrap();

    let snapshot = |planes: &WorkspacePlanes<Vec<u32>>| {
        planes
            .iter_planes()
            .filter(|p| p.workspaces().iter().any(|ws| !ws.is_empty()))
            .map(|p| (p.id(), p.workspaces().to_vec(), p.active_workspace_idx()))
            .collect::<Vec<_>>()
    };
    let expected = snapshot(&planes);
    let extracted = planes.extract_workspaces_where(Vec::is_empty);
    assert_eq!(extracted.active_plane().id(), PlaneId::new(12));
    assert_eq!(planes.plane_count(), 3);
    assert_eq!(planes.active_plane().id(), b);
    assert_eq!(snapshot(&planes), expected);

    for id in [a, b] {
        planes.activate_plane_by_id(id).unwrap();
        assert_eq!(planes.active_plane().id(), id);
        assert_eq!(snapshot(&planes), expected);
    }
}

#[test]
fn extraction_tracks_surviving_selection_and_handles_empty_result() {
    let mut planes = WorkspacePlanes::from_planes(
        (1..=4)
            .map(|id| WorkspacePlane::new(PlaneId::new(id), vec![id], 0).unwrap())
            .collect(),
        2,
    )
    .unwrap();
    planes.extract_workspaces_where(|&id| id == 1);
    assert_eq!(planes.active_plane().id(), PlaneId::new(3));

    planes.extract_workspaces_where(|&id| id >= 3);
    assert_eq!(planes.active_plane().id(), PlaneId::new(2));

    planes.extract_workspaces_where(|_| true);
    assert!(planes.is_empty());
    assert_eq!(planes.active_plane_idx(), 0);
}
