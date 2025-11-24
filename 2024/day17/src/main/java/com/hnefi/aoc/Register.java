package com.hnefi.aoc;

import lombok.Getter;
import lombok.NonNull;
import lombok.Setter;
import lombok.ToString;
import lombok.experimental.SuperBuilder;

@SuperBuilder(toBuilder = true)
@ToString
public class Register {

    @NonNull
    @Getter
    @Setter
    private Integer _value;

    @NonNull
    @Getter
    private RegisterName name;
}
