//! Layout constraints, and the division of shared space according to them.
//!
//! Every element reports [`LayoutConstraints`]: for each dimension, a
//! [`SizeConstraint`] with a minimum, a maximum, and a growth factor.  A container uses
//! the constraints for its layout direction to decide, with [`allocate_space`], how much
//! of the space it shares among its children each one gets.

use ratatui::layout::Direction;

/// How an element wants to be sized in one dimension, when the space in that dimension
/// is shared among siblings: at least `min`, at most `max`, and a share of whatever
/// remains in proportion to `grow`.
///
/// A container allocates its space along its layout direction by first giving each
/// child its minimum, and then dividing what remains among the children in proportion
/// to their growth factors, never giving a child more than its maximum.  A child whose
/// factor is `0.0` stays at its minimum.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SizeConstraint {
    /// The least the element should be given.
    pub min: u16,
    /// The most the element should be given.  [`u16::MAX`] for no limit.
    pub max: u16,
    /// The element's share of the space left over once every sibling has its minimum,
    /// relative to its siblings' factors.  `0.0` means the element doesn't grow.
    pub grow: f32,
}

impl SizeConstraint {
    /// A constraint with the given minimum, maximum, and growth factor.
    pub const fn new(min: u16, max: u16, grow: f32) -> Self {
        Self { min, max, grow }
    }

    /// Exactly `size`, never more or less.
    pub const fn fixed(size: u16) -> Self {
        Self::new(size, size, 0.0)
    }

    /// At least `min`, and a share `grow` of what is left over.
    pub const fn at_least(min: u16, grow: f32) -> Self {
        Self::new(min, u16::MAX, grow)
    }

    /// Nothing required, and a share `grow` of what is left over.
    pub const fn fill(grow: f32) -> Self {
        Self::new(0, u16::MAX, grow)
    }

    /// The size this constraint settles on when it is the only one, given `available`
    /// space: the maximum it can grow to, or its minimum if it doesn't grow.
    pub fn alone(&self, available: u16) -> u16 {
        if self.grow <= 0.0 {
            self.min.min(available)
        } else {
            available.clamp(self.min.min(available), self.max)
        }
    }
}

/// How an element wants to be sized when space is shared among siblings: a
/// [`SizeConstraint`] for its width and one for its height.
///
/// The constraints determine how much of a shared space is allocated to the element: a
/// container uses the constraint for its own layout direction to divide that direction
/// among its children, and may use the other to size itself.  The rectangle an element
/// is then rendered into will not necessarily conform to its constraints.  In
/// particular, a horizontal container will typically render all of its children at its
/// full height, and a vertical container all of its children at its full width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutConstraints {
    /// The constraint on the element's width, used when its parent lays its children
    /// out horizontally.
    pub width: SizeConstraint,
    /// The constraint on the element's height, used when its parent lays its children
    /// out vertically.
    pub height: SizeConstraint,
}

impl LayoutConstraints {
    /// Constraints for an element that takes exactly `width` by `height`.
    pub const fn fixed(width: u16, height: u16) -> Self {
        Self {
            width: SizeConstraint::fixed(width),
            height: SizeConstraint::fixed(height),
        }
    }

    /// The constraint for the given direction: the width for a horizontal layout, the
    /// height for a vertical one.
    pub fn along(&self, direction: Direction) -> SizeConstraint {
        match direction {
            Direction::Horizontal => self.width,
            Direction::Vertical => self.height,
        }
    }
}

/// By default an element requires nothing and takes an equal share of whatever space is
/// available.
impl Default for LayoutConstraints {
    fn default() -> Self {
        Self {
            width: SizeConstraint::fill(1.0),
            height: SizeConstraint::fill(1.0),
        }
    }
}

/// Divide `total` cells among items with the given constraints: each gets its minimum
/// (in order, as far as the space goes), and what is left is shared in proportion to
/// the growth factors, never beyond an item's maximum.
pub fn allocate_space(total: u16, constraints: &[SizeConstraint]) -> Vec<u16> {
    let mut sizes = Vec::with_capacity(constraints.len());
    let mut remaining = total;
    for constraint in constraints {
        let size = constraint.min.min(remaining);
        sizes.push(size);
        remaining -= size;
    }
    // Share the rest, repeating while the maximums leave some of it unspent.
    while remaining > 0 {
        let growing: Vec<usize> = (0..constraints.len())
            .filter(|&i| constraints[i].grow > 0.0 && sizes[i] < constraints[i].max)
            .collect();
        let total_grow: f32 = growing.iter().map(|&i| constraints[i].grow).sum();
        if total_grow <= 0.0 {
            break;
        }
        let pool = remaining;
        for &i in &growing {
            let share = (f32::from(pool) * constraints[i].grow / total_grow).floor() as u16;
            let extra = share.min(constraints[i].max - sizes[i]).min(remaining);
            sizes[i] += extra;
            remaining -= extra;
        }
        // Rounding can leave a few cells unspent: hand them out one at a time.
        let mut handed_out = false;
        for &i in &growing {
            if remaining > 0 && sizes[i] < constraints[i].max {
                sizes[i] += 1;
                remaining -= 1;
                handed_out = true;
            }
        }
        if !handed_out {
            break;
        }
    }
    sizes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimums_come_first_in_order_as_far_as_the_space_goes() {
        let c = [
            SizeConstraint::fixed(3),
            SizeConstraint::fixed(4),
            SizeConstraint::fixed(5),
        ];
        assert_eq!(allocate_space(12, &c), [3, 4, 5]);
        assert_eq!(allocate_space(8, &c), [3, 4, 1]);
        assert_eq!(allocate_space(0, &c), [0, 0, 0]);
    }

    #[test]
    fn leftover_space_is_shared_in_proportion_to_growth() {
        let c = [
            SizeConstraint::fixed(2),
            SizeConstraint::fill(1.0),
            SizeConstraint::fill(3.0),
        ];
        assert_eq!(allocate_space(10, &c), [2, 2, 6]);
        assert_eq!(allocate_space(2, &c), [2, 0, 0]);
    }

    #[test]
    fn growth_stops_at_the_maximum_and_the_rest_goes_to_the_others() {
        let c = [SizeConstraint::new(0, 3, 1.0), SizeConstraint::fill(1.0)];
        assert_eq!(allocate_space(10, &c), [3, 7]);
        // Nothing left to grow: the space stays unused.
        let c = [SizeConstraint::new(1, 2, 1.0), SizeConstraint::fixed(1)];
        assert_eq!(allocate_space(10, &c), [2, 1]);
    }

    #[test]
    fn rounding_leftovers_are_handed_out_one_cell_at_a_time() {
        let c = [SizeConstraint::fill(1.0); 3];
        assert_eq!(allocate_space(10, &c), [4, 3, 3]);
        assert_eq!(allocate_space(11, &c), [4, 4, 3]);
    }
}
