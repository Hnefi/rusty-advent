package com.hnefi.aoc;

import lombok.NonNull;
import lombok.RequiredArgsConstructor;

@RequiredArgsConstructor
public abstract class Instruction {

    @NonNull
    private Opcode opcode;

    @NonNull
    private Operand operand;

    private Register destinationRegister;

    private Register sourceRegister;
}
