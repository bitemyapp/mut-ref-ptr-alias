#[cfg(test)]
use std::ptr;

fn main() {
    println!("Hello, world!");
}

#[test]
fn test_aliasing_mutable_pointers_from_single_reference() {
    let mut data = [1, 2, 3, 4, 5];
    let slice = &mut data[..];

    // Get the base pointer once
    let base_ptr = slice.as_mut_ptr();

    // Create aliasing pointers by offsetting or copying the same pointer
    let ptr1 = base_ptr;
    let ptr2 = base_ptr; // Same pointer, aliasing ptr1
    let ptr3 = unsafe { base_ptr.add(2) }; // Points into the middle

    unsafe {
        // Use ptr1
        *ptr1 = 10;

        // Use ptr2 (aliases ptr1)
        *ptr2 = 20;

        // Use ptr3 (aliases part of the slice)
        *ptr3 = 30;
    }

    assert_eq!(data, [20, 2, 30, 4, 5]);
}

#[test]
fn test_simultaneous_read_write_through_aliasing_pointers() {
    let mut data = [1, 2, 3, 4, 5];
    let slice = &mut data[..];

    unsafe {
        let base_ptr = slice.as_mut_ptr();
        let read_ptr = base_ptr as *const u8; // Cast to const, don't call as_ptr()
        let write_ptr = base_ptr;

        // Read from one pointer
        let value = *read_ptr;

        // Write through aliasing pointer
        *write_ptr = value + 10;
    }

    assert_eq!(data[0], 11);
}

#[test]
fn test_passing_aliasing_pointers_to_function() {
    fn copy_in_place(src: *const u8, dst: *mut u8, len: usize) {
        unsafe {
            // Simulates what the C++ function might do
            for i in 0..len {
                *dst.add(i) = *src.add(i);
            }
        }
    }

    let mut data = [1, 2, 3, 4, 5];
    let slice = &mut data[..];

    let ptr = slice.as_mut_ptr();
    // Pass the same pointer as both src and dst (aliasing)
    copy_in_place(ptr, ptr, slice.len());

    // Data unchanged because we copied in place
    assert_eq!(data, [1, 2, 3, 4, 5]);
}

#[test]
fn test_using_addr_of_mut() {
    let mut data = [1, 2, 3, 4, 5];

    unsafe {
        // Use addr_of_mut! to get raw pointers without going through references
        let ptr1 = ptr::addr_of_mut!(data[0]);
        let ptr2 = ptr::addr_of_mut!(data[0]); // Aliasing pointer
        let ptr3 = ptr::addr_of_mut!(data[2]);

        *ptr1 = 10;
        *ptr2 = 20;
        *ptr3 = 30;
    }

    assert_eq!(data, [20, 2, 30, 4, 5]);
}
