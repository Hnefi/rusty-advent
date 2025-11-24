package com.hnefi.aoc;

import java.util.ArrayList;

import lombok.Getter;
import lombok.NonNull;
import lombok.ToString;
import lombok.experimental.SuperBuilder;

@SuperBuilder(
    toBuilder = true
)
@ToString
public class OutputRegister extends Register {

    @Getter
    @NonNull
    public final ArrayList<Integer> outputs;
}
