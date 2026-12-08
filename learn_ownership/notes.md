# Learn Ownership
Ownership is a set of rules that manages how memory is managed in a Rust program

## The Stack and the Heap
- Both the stack and the heap are parts of memory available to be used by the program, but they are structed in different ways
- The stack stores the values in the order it gets them and removes the values in the opposite order aka LIFO
- Adding data is called pushing into the stack, and removing data is called popping off the stack
- All data stored in the stack must have have a fixed size
- Any data that have unknown size must be stored in the heap
- The heap on the other side is less organized, as when we put data on the heap, we request a certain amount enough to store the data, marks It as being used, and returns a POINTER. This is called allocating on the heap
- Because the pointer is a known, fixed size. It can be stored on the stack, but when we want the actual data, we must follow the pointer
- A function's parameters and its local variables are all stored in the stack

## Ownership rules
- There are 3 main rules for ownership : 
  - Each value in Rust has one owner
  - There can only be one owner at a time
  - When the owner goes out of scope, the value gets dropped immediately
