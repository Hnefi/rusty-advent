package com.hnefi.aoc;

public enum RegisterName {
    A,
    B,
    C,
    IP,
    OUT;

    static RegisterName fromString(final String src) {
        if (src.equalsIgnoreCase(A.toString())) {
            return A;
        } else if (src.equalsIgnoreCase(B.toString())) {
            return B;
        } else if (src.equalsIgnoreCase(C.toString())) {
            return C;
        } else {
            throw new IllegalArgumentException("Register string not possible to map to a well-formed register name: " + src);
        }
    }
}
