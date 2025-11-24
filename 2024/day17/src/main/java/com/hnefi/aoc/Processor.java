package com.hnefi.aoc;

import java.util.ArrayList;
import java.util.HashMap;

import lombok.Builder;
import lombok.ToString;

@Builder(toBuilder = true)
@ToString
public class Processor {

    /* Processor state variables:
    1. Registers.
    2. The instruction memory.
    3. Anything else?
    */
    private final HashMap<RegisterName, Register> registers;
    private final ArrayList<Integer> iMemory;


    public void run() {
        boolean halted = false;
        while (!halted) {
            // Fetch the value of the iMemory

            // Build the Instruction, Opcode, etc...

            // Execute it.

            // Determine if the processor has to halt.
        }
    }
}
