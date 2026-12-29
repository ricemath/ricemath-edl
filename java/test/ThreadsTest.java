import com.ricemath.edl.Edl;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicInteger;

/** Four threads call the library at the same time and get the same value. */
public final class ThreadsTest {
    private ThreadsTest() {
    }

    /**
     * Runs the check.
     *
     * @param args not used
     * @throws InterruptedException when a thread is interrupted
     */
    public static void main(String[] args) throws InterruptedException {
        double want = Edl.debyeLength(6000.0, 1e18);
        AtomicInteger bad = new AtomicInteger();
        List<Thread> threads = new ArrayList<>();
        for (int t = 0; t < 4; t++) {
            Thread thread = new Thread(() -> {
                for (int i = 0; i < 2000; i++) {
                    if (Edl.debyeLength(6000.0, 1e18) != want || Edl.canopyDiameterU(
                        new com.ricemath.edl.Measured(40.0, 1.0), com.ricemath.edl.Measured.exact(0.8)).value() <= 0) {
                        bad.incrementAndGet();
                    }
                }
            });
            threads.add(thread);
            thread.start();
        }
        for (Thread thread : threads) {
            thread.join();
        }
        T.equal(bad.get(), 0, "wrong results in threads");
        T.done("ThreadsTest");
    }
}
