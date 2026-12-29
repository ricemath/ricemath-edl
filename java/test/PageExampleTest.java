import java.io.ByteArrayOutputStream;
import java.io.PrintStream;
import java.nio.file.Files;

/** Runs the example of the user page and checks its output and that the page shows both. */
public final class PageExampleTest {
    private PageExampleTest() {
    }

    /**
     * Runs the check.
     *
     * @param args not used
     * @throws Exception when a file cannot be read
     */
    public static void main(String[] args) throws Exception {
        PrintStream old = System.out;
        ByteArrayOutputStream capture = new ByteArrayOutputStream();
        System.setOut(new PrintStream(capture, true, "UTF-8"));
        try {
            Example.main(new String[0]);
        } finally {
            System.setOut(old);
        }
        String got = capture.toString("UTF-8");
        String want = Files.readString(T.root().resolve("java/examples/example.expected"));
        T.equal(got, want, "example output");
        String page = Files.readString(T.root().resolve("java/README.md"));
        T.check(page.stripTrailing().endsWith("<!-- user-page -->"), "user page mark");
        T.check(page.contains(Files.readString(T.root().resolve("java/examples/Example.java"))),
            "page shows the example");
        T.check(page.contains(want), "page shows the output");
        T.done("PageExampleTest");
    }
}
