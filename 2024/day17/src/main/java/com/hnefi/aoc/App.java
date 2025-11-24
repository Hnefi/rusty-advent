package com.hnefi.aoc;

import java.io.BufferedReader;
import java.io.FileNotFoundException;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.logging.Level;
import java.util.logging.Logger;


public class App {
    public static void main(String[] args) {
        final String ifile = args[0];
        final Logger logger = Logger.getLogger("Main");

        final ArrayList<Integer> iMemory = new ArrayList<>();
        final HashMap<RegisterName, Register> registers = new HashMap<>();

        try {
            final BufferedReader reader = Files.newBufferedReader(Path.of(ifile));

            while (true) {
                final String line = reader.readLine();
                if (line == null) {
                    break;
                }
                // logger.log(Level.INFO, "Read line: " + line);

                if (line.contains("Register")) {
                    // this is a register object, build one
                    final String[] stringSplit = line.split(" ");
                    final String registerNameString = stringSplit[1].replaceAll(":", "");
                    final RegisterName registerName = RegisterName.fromString(registerNameString);
                    final String registerValue = stringSplit[2];

                    final Register newRegister = Register.builder()
                        ._value(Integer.valueOf(registerValue))
                        .name(registerName)
                        .build();
                    final Register currentValue = registers.putIfAbsent(registerName, newRegister);
                    if (currentValue != null) {
                        logger.log(Level.WARNING, "Register name %s was already mapped in the register map!!!".formatted(registerName));
                    }
                } else if (line.contains("Program: ")) {
                    // this is the instruction memory, split the string into a bunch of "address/value" pairs
                    final String[] split = line.split(":");
                    final String vals = split[1].replace(" ", "");
                    final String[] v = vals.split(",");
                    for (final String memoryValue: v) {
                        iMemory.add(Integer.valueOf(memoryValue));
                    }
                } else {
                    logger.log(Level.WARNING, "Line was not a register or part of the program... Dropping line = " + line);
                }
            }

            // Once we break out of this parsing loop, create the special IP register and initialize its value to zero
            // (the first location in the instruction memory). Also create the special OUT register which holds a string,
            // not a value.
            final Register ipRegister = Register.builder()
                ._value(0)
                .name(RegisterName.IP)
                .build();
            registers.put(RegisterName.IP, ipRegister);

            final OutputRegister outputRegister = OutputRegister.builder()
                .name(RegisterName.OUT)
                ._value(0) // not used
                .outputs(new ArrayList<>())
                .build();
            registers.put(RegisterName.OUT, outputRegister);

            reader.close();
        } catch (final FileNotFoundException e) {
            System.err.println("Cannot find file..." + e);
        } catch (final IOException e) {
            System.err.println("IOException: " + e);
        }

        final Processor processor = new Processor(registers, iMemory);
        logger.log(Level.INFO, "Parsed processor instance " + processor);

        logger.log(Level.INFO, "Executing processor...");
        processor.run();
        logger.log(Level.INFO, "Processing finished");
    }
}
