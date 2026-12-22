import com.ricemath.orbit.Direction;
import com.ricemath.orbit.Orbit;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicReference;

/** Calls methods from 4 threads at once and compares with the single-thread result. */
public final class ThreadTest {
    private ThreadTest() {
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     * @throws Exception when a thread fails
     */
    public static void main(String[] args) throws Exception {
        Orbit.State start = new Orbit.State(7000.0, 0.0, 0.0, 0.0, 7.5, 0.0);
        Orbit.State want = Orbit.propagate(start, 600.0, 398600.4418);
        Orbit.LambertResult lambertWant = Orbit.lambert(new double[] {1, 0, 0},
                new double[] {0, 1, 0}, 1.0, 1.0, Direction.PROGRADE);
        AtomicReference<Throwable> failure = new AtomicReference<>();
        List<Thread> threads = new ArrayList<>();
        for (int t = 0; t < 4; t++) {
            Thread thread = new Thread(() -> {
                try {
                    for (int i = 0; i < 2000; i++) {
                        Check.that(Orbit.propagate(start, 600.0, 398600.4418).equals(want),
                                "propagate differs");
                        Check.that(Orbit.lambert(new double[] {1, 0, 0}, new double[] {0, 1, 0},
                                1.0, 1.0, Direction.PROGRADE).equals(lambertWant),
                                "lambert differs");
                    }
                } catch (Throwable e) {
                    failure.compareAndSet(null, e);
                }
            });
            threads.add(thread);
            thread.start();
        }
        for (Thread thread : threads) {
            thread.join();
        }
        if (failure.get() != null) {
            throw new AssertionError(failure.get());
        }
        System.out.println("ThreadTest ok: 4 threads");
    }
}
