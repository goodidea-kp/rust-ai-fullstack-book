package com.company;

import java.io.FileWriter;
import java.io.IOException;

public class GcCleanupDemo {
    static class Leaky {
        private final FileWriter fw;

        Leaky(String path) throws IOException {
            fw = new FileWriter(path, true);
        }

        // Finalizers/Cleaner timing is nondeterministic; don't rely on it.
        @Override
        protected void finalize() throws Throwable {
            // Might never run before process exit, or run on a different thread, at an arbitrary time.
            fw.close();
        }

        void writeLine(String s) throws IOException {
            fw.write(s + "\n");
        }
    }

    public static void main(String[] args) throws Exception {
        for (int i = 0; i < 100000; i++) {
            Leaky l = new Leaky("output.log");
            l.writeLine("line " + i);
            // Object becomes unreachable here; close relies on GC finalization timing.
        }
        // Depending on GC behavior, many file descriptors may remain open far longer than expected
        // leading to intermittent "Too many open files" or partially flushed output.
        System.gc(); // Even this does NOT guarantee timely finalization or close.
    }
}
