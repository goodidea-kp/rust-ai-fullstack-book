package com.company;

import java.io.FileWriter;
import java.io.IOException;

public class GcCleanupDemo {
    static class Leaky implements AutoCloseable {
        private final FileWriter fw;

        Leaky(String path) throws IOException {
            fw = new FileWriter(path, true);
        }

        // Finalizers/Cleaner timing is nondeterministic; don't rely on it.
        @Override
        public void close() throws IOException {
            fw.close();
        }

        void writeLine(String s) throws IOException {
            fw.write(s + "\n");
        }
    }

    public static void main(String[] args) throws Exception {
        for (int i = 0; i < 100000; i++) {
            try (Leaky l = new Leaky("output.log")) {//<-- AutoClosable 'magic' happened here. That makes close resource is more deterministic
                l.writeLine("line " + i);
            }
        }
    }

}
