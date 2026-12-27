// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//
// Corpus runner of the Orekit 14 port oracle (ADR-0021 §5, ORK-004; OREKIT-PORT-PLAN.md O0).
// FerroAstro's own code, compiled in the image against the pinned Orekit 14.0 and Hipparchus 5.0
// jars. It will call Orekit's documented API only, exchange plain files, and never contains code
// taken from Orekit or Hipparchus.
//
// Usage: java -cp '/opt/orekit/lib/*:/opt/orekit/classes' CorpusRunner FAMILY OUT_DIR [INPUT ...]
//
// Every output file starts with a provenance header of '#' lines (tool, family, Orekit and
// Hipparchus versions and commits, JDK, runner commit, image digest, SHA-256 of every input),
// followed by the data rows. Only the data rows are compared byte for byte when a corpus is
// regenerated; the header names the run. The runner commit and the image digest come from
// FA_ORACLE_RUNNER_SHA and FA_ORACLE_IMAGE_DIGEST (set by tools/oracles/run_oracles.sh), since an
// image cannot know its own digest.
//
// Families:
//   provenance  one row per jar on the class path: file name, Bundle-Version, SHA-256. It needs
//               no data and no Orekit call, and proves that the image runs and that its output
//               is reproducible.
//   smoke       one date, one frame transform (OREKIT-PORT-PLAN.md O0). Inputs, in this order:
//               the pinned USNO leap-second table (tests/data/MANIFEST.toml usno-tai-utc) and the
//               pinned USNO EOP finals2000A.all (usno-finals2000a-all). The runner copies them
//               under the file names Orekit's default loaders recognise into a private directory,
//               builds an explicit LazyLoadedDataContext on that directory only (no orekit-data,
//               no DataContext.getDefault()), and records, at 2020-01-01T00:00:00 UTC: the
//               TAI-UTC, TT-TAI and UT1-UTC offsets, the EOP pole and nutation corrections, and
//               the GCRF -> ITRF (IERS 2010, simple EOP) rotation as quaternion and matrix, plus
//               one transformed position. Every value is written as Java's hex-float text, so
//               the data rows are exact. The IERS 2010 precession-nutation tables come from
//               inside the pinned Orekit jar (pinned by its SHA-256 in the Dockerfile). That
//               in-jar use is allowed inside this oracle image only (founder decision 2026-12-24,
//               "Allow in the oracle (Recommended)"); anything the Rust port uses fetches those
//               tables from the IERS and pins them by SHA-256 (O3), as approved on 2026-12-18.
//   time-offset      TimeOffset (construction, arithmetic, rounding, comparison, parsing and
//                    formatting) on a fixed and seeded input list; no data (RefsysTime.java).
//   date-components  DateComponents and Month (calendar, ordinal and week dates, J2000 day
//                    offsets, the public epochs, parsing and formatting); no data.
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.ArrayList;
import java.util.HexFormat;
import java.util.List;
import java.util.jar.JarFile;
import java.util.jar.Manifest;
import java.util.stream.Stream;
import org.hipparchus.geometry.euclidean.threed.Rotation;
import org.hipparchus.geometry.euclidean.threed.Vector3D;
import org.orekit.data.DirectoryCrawler;
import org.orekit.data.LazyLoadedDataContext;
import org.orekit.frames.EOPHistory;
import org.orekit.frames.Frame;
import org.orekit.frames.Frames;
import org.orekit.frames.Transform;
import org.orekit.time.AbsoluteDate;
import org.orekit.time.TimeScale;
import org.orekit.time.TimeScales;
import org.orekit.utils.IERSConventions;

public final class CorpusRunner {
  private static final Path LIB = Paths.get("/opt/orekit/lib");

  private CorpusRunner() {}

  public static void main(String[] args) throws IOException, NoSuchAlgorithmException {
    if (args.length < 2) {
      System.err.println("usage: CorpusRunner FAMILY OUT_DIR [INPUT ...]");
      System.exit(2);
    }
    String family = args[0];
    Path outDir = Paths.get(args[1]);
    List<Path> inputs = new ArrayList<>();
    for (int i = 2; i < args.length; i++) {
      inputs.add(Paths.get(args[i]));
    }
    List<String> rows;
    switch (family) {
      case "provenance":
        rows = provenanceRows();
        break;
      case "smoke":
        rows = smokeRows(inputs);
        break;
      case "time-offset":
        rows = RefsysTime.timeOffsetRows();
        break;
      case "date-components":
        rows = RefsysTime.dateComponentsRows();
        break;
      default:
        System.err.println("unknown family: " + family);
        System.exit(2);
        return;
    }
    Files.createDirectories(outDir);
    Path out = outDir.resolve("orekit14-" + family + ".csv");
    StringBuilder text = new StringBuilder(header(family, inputs));
    for (String row : rows) {
      text.append(row).append('\n');
    }
    Files.write(out, text.toString().getBytes(StandardCharsets.UTF_8));
    System.err.println("wrote " + out + " (" + (rows.size() - 1) + " data rows)");
  }

  /** The '#' provenance lines that open every output file. */
  private static String header(String family, List<Path> inputs)
      throws IOException, NoSuchAlgorithmException {
    StringBuilder h = new StringBuilder();
    // REUSE header of the generated file (FerroAstro output, Apache-2.0); split so that this
    // source file itself carries only its own SPDX header.
    h.append("# SPDX-" + "FileCopyrightText: 2026 Proper-Time Physics Institute\n");
    h.append("# SPDX-" + "License-Identifier: Apache-2.0\n");
    h.append("# tool: FerroAstro orekit14 corpus runner (ci/oracles/orekit14)\n");
    h.append("# family: ").append(family).append('\n');
    h.append("# orekit: ").append(env("FA_OREKIT_VERSION")).append(" commit ")
        .append(env("FA_OREKIT_COMMIT")).append('\n');
    h.append("# hipparchus: ").append(env("FA_HIPPARCHUS_VERSION")).append(" commit ")
        .append(env("FA_HIPPARCHUS_COMMIT")).append('\n');
    h.append("# java: ").append(System.getProperty("java.runtime.version")).append('\n');
    h.append("# runner-commit: ").append(env("FA_ORACLE_RUNNER_SHA")).append('\n');
    h.append("# image-digest: ").append(env("FA_ORACLE_IMAGE_DIGEST")).append('\n');
    if (inputs.isEmpty()) {
      h.append("# input: none\n");
    }
    for (Path in : inputs) {
      h.append("# input: ").append(in.getFileName()).append(" sha256 ")
          .append(sha256(in)).append('\n');
    }
    return h.toString();
  }

  /** Family `provenance`: a CSV header line, then one row per jar, sorted by file name. */
  private static List<String> provenanceRows() throws IOException, NoSuchAlgorithmException {
    List<Path> jars;
    try (Stream<Path> s = Files.list(LIB)) {
      jars = s.filter(p -> p.getFileName().toString().endsWith(".jar")).sorted().toList();
    }
    List<String> rows = new ArrayList<>();
    rows.add("jar,bundle_version,sha256");
    for (Path jar : jars) {
      String version;
      try (JarFile jf = new JarFile(jar.toFile())) {
        Manifest m = jf.getManifest();
        version = m == null ? "" : m.getMainAttributes().getValue("Bundle-Version");
      }
      rows.add(jar.getFileName() + "," + (version == null ? "" : version) + "," + sha256(jar));
    }
    return rows;
  }

  /**
   * Family `smoke`: one date and one frame transform from the pinned leap-second and EOP files.
   * Rows are `quantity,value`, value as Java hex-float text (exact).
   */
  private static List<String> smokeRows(List<Path> inputs) throws IOException {
    if (inputs.size() != 2) {
      System.err.println("smoke needs 2 inputs: tai-utc.dat finals2000A.all");
      System.exit(2);
    }
    Path dir = Files.createTempDirectory("orekit14-smoke-");
    Path leap = dir.resolve("tai-utc.dat");
    Path finals = dir.resolve("finals2000A.all");
    try {
      Files.copy(inputs.get(0), leap);
      Files.copy(inputs.get(1), finals);
      return smokeRowsIn(dir);
    } finally {
      Files.deleteIfExists(leap);
      Files.deleteIfExists(finals);
      Files.deleteIfExists(dir);
    }
  }

  /** The smoke rows, from a directory holding exactly the two renamed input files. */
  private static List<String> smokeRowsIn(Path dir) {
    LazyLoadedDataContext ctx = new LazyLoadedDataContext();
    ctx.getDataProvidersManager().addProvider(new DirectoryCrawler(dir.toFile()));
    TimeScales ts = ctx.getTimeScales();
    TimeScale utc = ts.getUTC();
    TimeScale tt = ts.getTT();
    TimeScale ut1 = ts.getUT1(IERSConventions.IERS_2010, true);
    AbsoluteDate date = new AbsoluteDate(2020, 1, 1, 0, 0, 0.0, utc);
    Frames frames = ctx.getFrames();
    Frame gcrf = frames.getGCRF();
    Frame itrf = frames.getITRF(IERSConventions.IERS_2010, true);
    EOPHistory eop = frames.getEOPHistory(IERSConventions.IERS_2010, true);
    Transform t = gcrf.getTransformTo(itrf, date);
    Rotation r = t.getRotation();
    double[][] m = r.getMatrix();
    Vector3D p = t.transformPosition(new Vector3D(7.0e6, 0.0, 0.0));

    List<String> rows = new ArrayList<>();
    rows.add("quantity,value");
    rows.add(row("date_utc_iso", date.toString(utc)));
    rows.add(row("utc_minus_tai_s", utc.offsetFromTAI(date).toDouble()));
    rows.add(row("tt_minus_tai_s", tt.offsetFromTAI(date).toDouble()));
    rows.add(row("ut1_minus_tai_s", ut1.offsetFromTAI(date).toDouble()));
    rows.add(row("eop_ut1_minus_utc_s", eop.getUT1MinusUTC(date)));
    rows.add(row("pole_xp_rad", eop.getPoleCorrection(date).getXp()));
    rows.add(row("pole_yp_rad", eop.getPoleCorrection(date).getYp()));
    double[] nut = eop.getNonRotatingOriginNutationCorrection(date);
    rows.add(row("nro_dx_rad", nut[0]));
    rows.add(row("nro_dy_rad", nut[1]));
    rows.add(row("gcrf_to_itrf_q0", r.getQ0()));
    rows.add(row("gcrf_to_itrf_q1", r.getQ1()));
    rows.add(row("gcrf_to_itrf_q2", r.getQ2()));
    rows.add(row("gcrf_to_itrf_q3", r.getQ3()));
    for (int i = 0; i < 3; i++) {
      for (int j = 0; j < 3; j++) {
        rows.add(row("gcrf_to_itrf_m" + i + j, m[i][j]));
      }
    }
    rows.add(row("itrf_of_gcrf_7e6_0_0_x_m", p.getX()));
    rows.add(row("itrf_of_gcrf_7e6_0_0_y_m", p.getY()));
    rows.add(row("itrf_of_gcrf_7e6_0_0_z_m", p.getZ()));
    return rows;
  }

  private static String row(String name, double v) {
    return name + "," + Double.toHexString(v);
  }

  private static String row(String name, String v) {
    return name + "," + v;
  }

  private static String env(String name) {
    String v = System.getenv(name);
    return v == null || v.isEmpty() ? "unset" : v;
  }

  private static String sha256(Path file) throws IOException, NoSuchAlgorithmException {
    MessageDigest md = MessageDigest.getInstance("SHA-256");
    try (InputStream in = Files.newInputStream(file)) {
      byte[] buf = new byte[1 << 16];
      int n;
      while ((n = in.read(buf)) > 0) {
        md.update(buf, 0, n);
      }
    }
    return HexFormat.of().formatHex(md.digest());
  }
}
