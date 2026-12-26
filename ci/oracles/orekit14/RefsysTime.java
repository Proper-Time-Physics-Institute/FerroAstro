// SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
// SPDX-License-Identifier: Apache-2.0
//
// Corpus families `time-offset` and `date-components` of the Orekit 14 port oracle (ADR-0021 §5,
// ORK-004, ORK-007; OREKIT-PORT-PLAN.md O2, first unit). FerroAstro's own code: it calls Orekit's
// documented public API only and contains no code taken from Orekit or Hipparchus.
//
// Every data row is `op,args,result`:
//   op      the operation name (fixed list below);
//   args    the inputs, ';'-separated, each encoded as
//             a decimal integer (long or int),
//             a TimeOffset `seconds:attoseconds` (its two longs, special values included),
//             a double as Java hex-float text (Double.toHexString; NaN, Infinity, -Infinity),
//             a string as `s` followed by the hex of its UTF-8 bytes (so no field holds a comma),
//             or a TimeUnit / epoch / Month name;
//   result  `ok:` and the outputs encoded as above, or `err:` and the error kind: the name of the
//           Orekit (or Hipparchus) message enum for Orekit exceptions, otherwise the Java exception
//           class simple name. Error message text is not part of parity (ADR-0021 §5).
// Inputs are a fixed list plus draws from java.util.Random with a fixed seed, whose algorithm the
// Java specification defines, so the rows are reproducible. No data file, no network, no clock.
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HexFormat;
import java.util.List;
import java.util.Random;
import java.util.concurrent.TimeUnit;
import java.util.function.Supplier;
import org.orekit.errors.LocalizedException;
import org.orekit.time.DateComponents;
import org.orekit.time.Month;
import org.orekit.time.TimeOffset;

final class RefsysTime {
  private static final long SEED = 20261226L;
  private static final long ATTOS = 1000000000000000000L;

  private RefsysTime() {}

  // ---------------------------------------------------------------- encoding

  static String enc(TimeOffset t) {
    return t.getSeconds() + ":" + t.getAttoSeconds();
  }

  static String enc(double d) {
    return Double.toHexString(d);
  }

  static String enc(String s) {
    return "s" + HexFormat.of().formatHex(s.getBytes(StandardCharsets.UTF_8));
  }

  static String errKind(Throwable t) {
    if (t instanceof LocalizedException le && le.getSpecifier() instanceof Enum<?> e) {
      return e.name();
    }
    return t.getClass().getSimpleName();
  }

  /** One row; the supplier returns the `;`-joined outputs, or throws. */
  static String row(String op, String args, Supplier<String> result) {
    String r;
    try {
      r = "ok:" + result.get();
    } catch (RuntimeException e) {
      r = "err:" + errKind(e);
    }
    return op + "," + args + "," + r;
  }

  static String join(Object... parts) {
    StringBuilder b = new StringBuilder();
    for (int i = 0; i < parts.length; i++) {
      if (i > 0) {
        b.append(';');
      }
      b.append(parts[i]);
    }
    return b.toString();
  }

  // ---------------------------------------------------------------- time-offset

  static List<TimeOffset> specialOffsets() {
    List<TimeOffset> l = new ArrayList<>();
    l.add(TimeOffset.ZERO);
    l.add(TimeOffset.ATTOSECOND);
    l.add(TimeOffset.FEMTOSECOND);
    l.add(TimeOffset.NANOSECOND);
    l.add(TimeOffset.MILLISECOND);
    l.add(TimeOffset.SECOND);
    l.add(TimeOffset.MINUTE);
    l.add(TimeOffset.HOUR);
    l.add(TimeOffset.DAY);
    l.add(TimeOffset.DAY_WITH_POSITIVE_LEAP);
    l.add(TimeOffset.NaN);
    l.add(TimeOffset.POSITIVE_INFINITY);
    l.add(TimeOffset.NEGATIVE_INFINITY);
    l.add(new TimeOffset(0L, ATTOS / 2));
    l.add(new TimeOffset(0L, ATTOS / 2 + 1));
    l.add(new TimeOffset(-1L, ATTOS - 1));
    l.add(new TimeOffset(-1L, ATTOS / 2));
    l.add(new TimeOffset(Long.MAX_VALUE, ATTOS - 1));
    l.add(new TimeOffset(Long.MIN_VALUE, 0L));
    l.add(new TimeOffset(Long.MIN_VALUE + 1, 1L));
    l.add(new TimeOffset(123456789L, 987654321987654321L));
    l.add(new TimeOffset(-123456789L, 12345678901234567L));
    // exactly half a second past seconds beyond 2^53, where counting from the next second
    // (toDouble) rounds differently from adding one half
    l.add(new TimeOffset(9007199254740993L, ATTOS / 2));
    l.add(new TimeOffset(9007199254740994L, ATTOS / 2));
    l.add(new TimeOffset(8355814255236055552L, ATTOS / 2));
    return l;
  }

  static List<TimeOffset> randomOffsets(Random rnd, int n) {
    List<TimeOffset> l = new ArrayList<>();
    for (int i = 0; i < n; i++) {
      long s;
      switch (i % 4) {
        case 0 -> s = rnd.nextInt(2000001) - 1000000L;
        case 1 -> s = rnd.nextLong() >> 20;
        case 2 -> s = rnd.nextInt(7) - 3L;
        default -> s = rnd.nextLong();
      }
      long a = Math.floorMod(rnd.nextLong(), ATTOS);
      l.add(new TimeOffset(s, a));
    }
    return l;
  }

  static List<Double> specialDoubles() {
    List<Double> l = new ArrayList<>(List.of(
        0.0, -0.0, 1.0, -1.0, 0.5, -0.5, 1.5, -1.5, 2.5, -2.5, 1.0e-18, -1.0e-18, 4.9e-324,
        Double.MIN_NORMAL, 1.0e-9, 0.1, -0.1, 86400.0, 1.0e9 + 0.25, 1.0e15 + 0.5, 4.5e15,
        9.2e18, -9.2e18, 9.223372036854775e18, 9.223372036854776e18, -9.223372036854776e18,
        1.0e19, -1.0e19, Double.MAX_VALUE, -Double.MAX_VALUE, Double.POSITIVE_INFINITY,
        Double.NEGATIVE_INFINITY, Double.NaN, 0.9999999999999999, -0.9999999999999999,
        0.49999999999999994, -0.49999999999999994, 123456.789, -98765.4321));
    return l;
  }

  static List<String> parseStrings() {
    return List.of(
        "0", "1", "-1", "+1", "1.5", "-1.5", ".5", "1.", "-.25", "1e3", "1E3", "1.5e+2", "1.5E-2",
        "-1.234e-5", "1e-18", "1e-19", "1e-40", "1e40", "-1e40", "0e40", "1e18", "1e19",
        "123.456789012345678901234", "0.000000000000000001", "0.0000000000000000001",
        "9223372036854775807", "9223372036854775808", "-9223372036854775808",
        "12345678901234567890", "1234567890123456789.5", "", "-", "+", ".", "e5", "1e", "1e-",
        "--1", "1-", "1+2", "1.2.3", "1e2e3", "abc", " 1", "1 ", "+∞", "-∞", "∞", "NaN", "nan",
        "NAN", "Infinity", "-0", "-0.0", "3.14159265358979323846264338327950288",
        "1e-2147483648", "1e99999999999", "86400.000000000000000001", "5e-1", "5E-0",
        // 20 digits whose 64-bit accumulation wraps to a non-negative value (2^64, 2^64 + 7)
        "18446744073709551616", "18446744073709551623", "1844674407370955161.6",
        // edges at the 19-digit limit and the exponent (refuting check of 2026-12-26)
        "9.223372036854775808e18", "9.223372036854775807e18", "0.1234567890123456789e19",
        "12345678901234567890e-1", "00000000000000000000001", "0000000000000000001",
        "-1e-18", "-1e-19", "-0.0000000000000000009", "1e-36", "1e-37", "1e-38",
        "1e+-1", "+NaN", "+-1",
        // non-ASCII Unicode decimal digits: Orekit decodes them as code point minus '0'; the port
        // refuses them (accepted divergence, founder decision 2026-12-26)
        "\u0661", "\u0663", "\uff11", "1e\u0663", "1.\u0663");
  }

  static final TimeUnit[] UNITS = {
    TimeUnit.DAYS, TimeUnit.HOURS, TimeUnit.MINUTES, TimeUnit.SECONDS, TimeUnit.MILLISECONDS,
    TimeUnit.MICROSECONDS, TimeUnit.NANOSECONDS
  };

  static List<String> timeOffsetRows() {
    Random rnd = new Random(SEED);
    List<TimeOffset> special = specialOffsets();
    List<TimeOffset> pool = new ArrayList<>(special);
    pool.addAll(randomOffsets(rnd, 40));
    List<String> rows = new ArrayList<>();
    rows.add("op,args,result");

    // constructor (seconds, attoseconds): normalization, including Java long wrap-around
    long[] sv = {0L, 1L, -1L, 7L, Long.MAX_VALUE, Long.MIN_VALUE, Long.MAX_VALUE - 3,
                 Long.MIN_VALUE + 3};
    long[] av = {0L, 1L, -1L, ATTOS - 1, ATTOS, ATTOS + 1, -ATTOS, -ATTOS - 1, 2 * ATTOS + 5,
                 Long.MAX_VALUE, Long.MIN_VALUE, -5 * ATTOS / 2};
    for (long s : sv) {
      for (long a : av) {
        rows.add(row("new", join(s, a), () -> enc(new TimeOffset(s, a))));
      }
    }
    for (int i = 0; i < 40; i++) {
      long s = rnd.nextLong() >> rnd.nextInt(64);
      long a = rnd.nextLong() >> rnd.nextInt(64);
      rows.add(row("new", join(s, a), () -> enc(new TimeOffset(s, a))));
    }

    // constructor from double
    List<Double> doubles = specialDoubles();
    for (int i = 0; i < 60; i++) {
      double d = switch (i % 3) {
        case 0 -> (rnd.nextDouble() - 0.5) * 2.0e6;
        case 1 -> (rnd.nextDouble() - 0.5) * Math.scalb(1.0, rnd.nextInt(120) - 60);
        default -> rnd.nextInt(100000) + rnd.nextInt(1 << 20) / (double) (1 << 20);
      };
      doubles.add(d);
    }
    for (double d : doubles) {
      rows.add(row("from_double", enc(d), () -> enc(new TimeOffset(d))));
    }

    // constructor from a count and a unit
    long[] counts = {0L, 1L, -1L, 999L, -999L, 1000L, -1001L, 123456789L, -123456789L,
                     Long.MAX_VALUE, Long.MIN_VALUE, 106751991167300L, 106751991167301L,
                     -106751991167301L, -106751991167300L, 2562047788015215L, 2562047788015216L,
                     -2562047788015215L, -2562047788015216L, 153722867280912929L,
                     153722867280912930L, -153722867280912929L, -153722867280912930L};
    for (TimeUnit u : UNITS) {
      for (long c : counts) {
        rows.add(row("from_unit", join(c, u.name()), () -> enc(new TimeOffset(c, u))));
      }
    }

    // predicates, negate, to_double, to_string, rounded values: on every pool element
    for (TimeOffset t : pool) {
      rows.add(row("predicates", enc(t), () -> join(t.isZero(), t.isFinite(), t.isNaN(),
          t.isInfinite(), t.isPositiveInfinity(), t.isNegativeInfinity())));
      rows.add(row("negate", enc(t), () -> enc(t.negate())));
      rows.add(row("to_double", enc(t), () -> enc(t.toDouble())));
      rows.add(row("to_string", enc(t), () -> enc(t.toString())));
      for (TimeUnit u : UNITS) {
        rows.add(row("rounded_time", join(enc(t), u.name()), () -> Long.toString(t.getRoundedTime(u))));
      }
      for (int digits : new int[] {-1, 0, 1, 3, 9, 17, 18, 19}) {
        rows.add(row("rounded_offset", join(enc(t), digits), () -> enc(t.getRoundedOffset(digits))));
      }
    }

    // binary operations on special x special, and on random pairs
    List<TimeOffset[]> pairs = new ArrayList<>();
    for (TimeOffset a : special) {
      for (TimeOffset b : special) {
        pairs.add(new TimeOffset[] {a, b});
      }
    }
    for (int i = 0; i < 120; i++) {
      pairs.add(new TimeOffset[] {pool.get(rnd.nextInt(pool.size())), pool.get(rnd.nextInt(pool.size()))});
    }
    for (TimeOffset[] p : pairs) {
      TimeOffset a = p[0];
      TimeOffset b = p[1];
      String args = join(enc(a), enc(b));
      rows.add(row("add", args, () -> enc(a.add(b))));
      rows.add(row("subtract", args, () -> enc(a.subtract(b))));
      rows.add(row("compare", args, () -> Integer.toString(Integer.signum(a.compareTo(b)))));
      rows.add(row("equals", args, () -> Boolean.toString(a.equals(b))));
    }

    // multiply and divide
    long[] factors = {0L, 1L, 2L, 3L, 7L, 10L, 1000L, 999999999L, 1000000000L, 1000000001L,
                      86400L, 4294967296L, 9223372036L, Long.MAX_VALUE, -1L, Long.MIN_VALUE};
    int[] divisors = {1, 2, 3, 7, 10, 60, 86400, 1000000007, Integer.MAX_VALUE, 0, -1,
                      Integer.MIN_VALUE};
    for (TimeOffset t : pool) {
      for (long f : factors) {
        rows.add(row("multiply", join(enc(t), f), () -> enc(t.multiply(f))));
      }
      for (int q : divisors) {
        rows.add(row("divide", join(enc(t), q), () -> enc(t.divide(q))));
      }
    }

    // running sums of 1 to 12 terms (normalization every 9 additions)
    for (int i = 0; i < 60; i++) {
      int n = 1 + rnd.nextInt(12);
      TimeOffset[] terms = new TimeOffset[n];
      StringBuilder args = new StringBuilder();
      for (int k = 0; k < n; k++) {
        terms[k] = i < 50 ? pool.get(13 + rnd.nextInt(pool.size() - 13))
                          : pool.get(rnd.nextInt(pool.size()));
        if (k > 0) {
          args.append(';');
        }
        args.append(enc(terms[k]));
      }
      rows.add(row("sum", args.toString(), () -> enc(new TimeOffset(terms))));
    }

    // long sums of near-one-second attosecond parts: without the normalization every nine
    // terms the attosecond accumulator would overflow
    TimeOffset nearOne = new TimeOffset(0L, ATTOS - 1);
    TimeOffset half = new TimeOffset(3L, ATTOS / 2 + 7);
    // n copies of the same near-one-second term: the accumulator overflows after ten of them
    // unless the sum is normalized every nine terms
    for (int n : new int[] {9, 10, 11, 19, 20}) {
      TimeOffset[] same = new TimeOffset[n];
      java.util.Arrays.fill(same, nearOne);
      rows.add(row("sum", String.join(";", java.util.Collections.nCopies(n, enc(nearOne))),
          () -> enc(new TimeOffset(same))));
    }
    for (int n : new int[] {9, 10, 11, 12, 17, 18, 19, 25, 40}) {
      TimeOffset[] terms = new TimeOffset[n];
      StringBuilder args = new StringBuilder();
      for (int k = 0; k < n; k++) {
        terms[k] = k % 3 == 2 ? half : nearOne;
        if (k > 0) {
          args.append(';');
        }
        args.append(enc(terms[k]));
      }
      rows.add(row("sum", args.toString(), () -> enc(new TimeOffset(terms))));
    }

    // linear combinations f1*t1 + ... + fk*tk, k = 1..5
    for (int i = 0; i < 60; i++) {
      int k = 1 + i % 5;
      long[] f = new long[k];
      TimeOffset[] t = new TimeOffset[k];
      StringBuilder args = new StringBuilder();
      for (int j = 0; j < k; j++) {
        f[j] = rnd.nextInt(2001) - 1000L;
        t[j] = pool.get(rnd.nextInt(pool.size()));
        if (j > 0) {
          args.append(';');
        }
        args.append(f[j]).append(';').append(enc(t[j]));
      }
      rows.add(row("linear", args.toString(), () -> enc(switch (k) {
        case 1 -> new TimeOffset(f[0], t[0]);
        case 2 -> new TimeOffset(f[0], t[0], f[1], t[1]);
        case 3 -> new TimeOffset(f[0], t[0], f[1], t[1], f[2], t[2]);
        case 4 -> new TimeOffset(f[0], t[0], f[1], t[1], f[2], t[2], f[3], t[3]);
        default -> new TimeOffset(f[0], t[0], f[1], t[1], f[2], t[2], f[3], t[3], f[4], t[4]);
      })));
    }

    // parsing
    List<String> strings = new ArrayList<>(parseStrings());
    for (TimeOffset t : pool) {
      strings.add(t.toString());
    }
    for (int i = 0; i < 40; i++) {
      strings.add(Double.toString((rnd.nextDouble() - 0.5) * Math.scalb(1.0, rnd.nextInt(80) - 40)));
    }
    for (String s : strings) {
      rows.add(row("parse", enc(s), () -> enc(TimeOffset.parse(s))));
    }
    return rows;
  }

  // ---------------------------------------------------------------- date-components

  static String encDate(DateComponents d) {
    return join(d.getYear(), d.getMonth(), d.getDay(), field(() -> d.getMonthEnum().name()),
        field(d::getJ2000Day), field(d::getMJD),
        field(d::getDayOfWeek), field(d::getDayOfYear), field(d::getCalendarWeek),
        field(() -> enc(d.toString())));
  }

  /** One output field that may itself throw: its value, or `err:` and the kind. */
  static String field(Supplier<Object> s) {
    try {
      return String.valueOf(s.get());
    } catch (RuntimeException e) {
      return "err:" + errKind(e);
    }
  }

  static List<String> dateComponentsRows() {
    Random rnd = new Random(SEED + 1);
    List<String> rows = new ArrayList<>();
    rows.add("op,args,result");

    // the public epochs
    String[] names = {"JULIAN_EPOCH", "MODIFIED_JULIAN_EPOCH", "FIFTIES_EPOCH", "CCSDS_EPOCH",
                      "GALILEO_EPOCH", "GPS_EPOCH", "QZSS_EPOCH", "NAVIC_EPOCH", "BEIDOU_EPOCH",
                      "GLONASS_EPOCH", "J2000_EPOCH", "JAVA_EPOCH", "MAX_EPOCH", "MIN_EPOCH"};
    DateComponents[] epochs = {DateComponents.JULIAN_EPOCH, DateComponents.MODIFIED_JULIAN_EPOCH,
                               DateComponents.FIFTIES_EPOCH, DateComponents.CCSDS_EPOCH,
                               DateComponents.GALILEO_EPOCH, DateComponents.GPS_EPOCH,
                               DateComponents.QZSS_EPOCH, DateComponents.NAVIC_EPOCH,
                               DateComponents.BEIDOU_EPOCH, DateComponents.GLONASS_EPOCH,
                               DateComponents.J2000_EPOCH, DateComponents.JAVA_EPOCH,
                               DateComponents.MAX_EPOCH, DateComponents.MIN_EPOCH};
    for (int i = 0; i < names.length; i++) {
      DateComponents e = epochs[i];
      rows.add(row("epoch", names[i], () -> encDate(e)));
    }

    // calendar dates: every day of selected years, plus edge years and random dates
    int[] years = {-4713, -4712, -101, -4, -1, 0, 1, 4, 100, 1500, 1580, 1581, 1582, 1583, 1600,
                   1700, 1899, 1900, 1904, 1999, 2000, 2001, 2004, 2024, 2100, 2400, 9999, 10000};
    for (int y : years) {
      for (int m = 0; m <= 13; m++) {
        for (int d : new int[] {0, 1, 4, 5, 14, 15, 28, 29, 30, 31, 32}) {
          final int fy = y;
          final int fm = m;
          rows.add(row("ymd", join(y, m, d), () -> encDate(new DateComponents(fy, fm, d))));
        }
      }
    }
    for (int i = 0; i < 300; i++) {
      int y = rnd.nextInt(6001) - 2000;
      int m = 1 + rnd.nextInt(12);
      int d = 1 + rnd.nextInt(31);
      rows.add(row("ymd", join(y, m, d), () -> encDate(new DateComponents(y, m, d))));
    }

    // J2000 day offsets: the calendar switches, the extremes and random offsets
    int[] offsets = {0, -1, 1, -152384, -152385, -152383, -730122, -730123, -730121, -730120,
                     -2451545, -2451546, 2147483647, -2147483648, 2147483646, -2147483647,
                     36524, 36525, 146096, 146097, -146097, 1000000000, -1000000000};
    for (int o : offsets) {
      rows.add(row("offset", Integer.toString(o), () -> encDate(new DateComponents(o))));
    }
    for (int i = 0; i < 300; i++) {
      int o = i % 2 == 0 ? rnd.nextInt(4000000) - 2000000 : rnd.nextInt();
      rows.add(row("offset", Integer.toString(o), () -> encDate(new DateComponents(o))));
    }

    // ordinal dates
    for (int y : new int[] {-1, 0, 1, 1582, 1900, 2000, 2023, 2024}) {
      for (int n : new int[] {-1, 0, 1, 59, 60, 61, 277, 278, 288, 355, 365, 366, 367}) {
        rows.add(row("year_day", join(y, n), () -> encDate(new DateComponents(y, n))));
      }
    }

    // week dates: first and last weeks of a span of years, and invalid weeks and days
    for (int y = 1995; y <= 2032; y++) {
      for (int w : new int[] {0, 1, 52, 53, 54}) {
        for (int d : new int[] {0, 1, 4, 7, 8}) {
          final int fy = y;
          rows.add(row("week", join(y, w, d),
              () -> encDate(DateComponents.createFromWeekComponents(fy, w, d))));
        }
      }
    }

    // parsing
    List<String> strings = new ArrayList<>(List.of(
        "2000-01-01", "20000101", "2000-001", "2000001", "2000-W01-1", "2000W011", "1582-10-04",
        "1582-10-05", "1582-10-15", "1582-288", "-0001-12-31", "-00011231", "-001-12-31",
        "0000-02-29", "1900-02-29", "2000-02-29", "2024-366", "2023-366", "2020-W53-7",
        "2021-W53-1", "12345-06-07", "123-06-07", "2000-1-1", "2000-13-01", "2000-00-10",
        "2000-W54-1", "2000-W01-8", "", "2000", "2000-01", "2000/01/01", "x2000-01-01",
        "2000-01-01 ", "99999999999-01-01", "-99999999999-01-01", "２０００-01-01",
        "2147483647-01-01", "-2147483648-01-01", "+2000-01-01", "2147483648-01-01",
        "-2147483649-01-01", "12345-001", "-1-001", "-0001-001", "12345-W01-1", "2000-W1-1",
        "\u0662000-01-01"));
    for (int i = 0; i < 60; i++) {
      DateComponents d = new DateComponents(rnd.nextInt(800000) - 400000);
      strings.add(d.toString());
    }
    for (String s : strings) {
      rows.add(row("parse", enc(s), () -> encDate(DateComponents.parseDate(s))));
    }

    // offsets from an epoch, including Java int wrap-around past MAX_EPOCH and MIN_EPOCH
    int[] epochOffsets = {0, 1, -1, 365, -365, 2147483647, -2147483648, 1000000, -1000000};
    for (int i = 0; i < names.length; i++) {
      DateComponents e = epochs[i];
      for (int o : epochOffsets) {
        rows.add(row("offset_from", join(names[i], o), () -> encDate(new DateComponents(e, o))));
      }
    }

    // year, Month enum and day
    for (int y : new int[] {-1, 0, 1582, 1900, 2000, 2023, 2024}) {
      for (Month m : Month.values()) {
        for (int d : new int[] {0, 1, 5, 15, 28, 29, 30, 31, 32}) {
          rows.add(row("ymd_enum", join(y, m.name(), d), () -> encDate(new DateComponents(y, m, d))));
        }
      }
    }

    // comparison and equality
    for (int i = 0; i < 60; i++) {
      DateComponents a = new DateComponents(rnd.nextInt(200) - 100);
      DateComponents b = new DateComponents(rnd.nextInt(200) - 100);
      String args = join(a.getYear(), a.getMonth(), a.getDay(), b.getYear(), b.getMonth(),
          b.getDay());
      rows.add(row("compare", args, () -> join(Integer.signum(a.compareTo(b)), a.equals(b))));
    }

    // months
    for (int n = -1; n <= 13; n++) {
      final int fn = n;
      rows.add(row("month_get", Integer.toString(n), () -> {
        Month m = Month.getMonth(fn);
        return join(m.name(), m.getNumber(), enc(m.getUpperCaseName()), enc(m.getLowerCaseName()),
            enc(m.getCapitalizedName()), enc(m.getUpperCaseAbbreviation()),
            enc(m.getLowerCaseAbbreviation()), enc(m.getCapitalizedAbbreviation()));
      }));
    }
    List<String> monthStrings = new ArrayList<>(List.of(
        "january", "JANUARY", "January", "jan", "JAN", "Jan", " feb ", "\tmar\n", "1", "01", "12",
        "13", "0", "-1", "+5", " 7 ", "sept", "sep", "september", "", "ja", "décembre", "dec.",
        "99999999999", "x", "\u0663", "\u0661\u0662", "\uff15"));
    for (String s : monthStrings) {
      rows.add(row("month_parse", enc(s), () -> Month.parseMonth(s).name()));
    }
    return rows;
  }
}
