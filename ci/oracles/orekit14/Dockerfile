# SPDX-FileCopyrightText: 2026 Proper-Time Physics Institute
# SPDX-License-Identifier: Apache-2.0
#
# Orekit 14.0 + Hipparchus 5.0 port oracle image (ADR-0021 §5, D-8; ORK-004; OREKIT-PORT-PLAN.md
# O0). Separate from ci/oracles/orekit, which stays at Orekit 13.1.9 / Hipparchus 4.0.3 for REF-006,
# so that a port re-pin never moves ladder evidence. It follows the oracle conventions: built
# locally (tools/oracles/run_oracles.sh build orekit14), never pushed, no FerroAstro build inside,
# plain files in and out.
# * Base image by digest: Eclipse Temurin JDK 21.0.13.1+2 on Ubuntu 24.04 (tag
#   21.0.13.1_2-jdk-noble, multi-platform index digest read from Docker Hub on 2026-12-18). Orekit
#   14.0 and Hipparchus 5.0 are compiled for Java 21 (class-file major version 65; the jars'
#   manifests require osgi.ee JavaSE 21), which Debian bookworm, the base of ci/oracles/orekit,
#   does not package. The digest fixes the exact JDK build.
# * Jars from Maven Central by URL and SHA-256: org.orekit:orekit:14.0 and the seven Hipparchus
#   5.0 modules that Orekit 14.0's pom declares as runtime dependencies (core, geometry, ode,
#   fitting, optim, filtering, stat). Each SHA-256 was computed on 2026-12-18 from a download whose
#   SHA-1 matched the .sha1 file next to it on Maven Central.
# * Source pins, for the provenance header only (the image contains no Orekit or Hipparchus source):
#   Orekit tag 14.0 = 884e7fdd3d818bbc119f72964bc22e58d46bd685; Hipparchus tag 5.0 =
#   3d7453207292e93c81fe737abb3a47491fa5a773 (ADR-0021 §2).
# * No data in the image. The smoke family reads the USNO leap-second and EOP files pinned in
#   tests/data/MANIFEST.toml (usno-tai-utc, usno-finals2000a-all), mounted read-only at run time,
#   never taken from orekit-data (ADR-0021 §9, ORK-005).
# * CorpusRunner.java (FerroAstro, Apache-2.0) is compiled here against the pinned jars.
FROM eclipse-temurin:21.0.13.1_2-jdk-noble@sha256:a14f6874e06bff96fbb3eba067a30fdb3581cf6ec59e1666b0e32b8635242138

ADD --checksum=sha256:14a2095c1b946b1e320bd8a73cade00b14f2802a3dd06cc81aef3316b822b00f \
    https://repo1.maven.org/maven2/org/orekit/orekit/14.0/orekit-14.0.jar /opt/orekit/lib/
ADD --checksum=sha256:41a39ee4d14fd11870a7eb3a3eeafd1a6e05e831b97680f7c7ecab83f747a68c \
    https://repo1.maven.org/maven2/org/hipparchus/hipparchus-core/5.0/hipparchus-core-5.0.jar /opt/orekit/lib/
ADD --checksum=sha256:1d01dd6c572fd18a36a1b14501d79947abe48791af8c3361b84c161e588e665e \
    https://repo1.maven.org/maven2/org/hipparchus/hipparchus-geometry/5.0/hipparchus-geometry-5.0.jar /opt/orekit/lib/
ADD --checksum=sha256:0a9c671777fdaf6170b39c3771f2c3a31ec84e31206a56cb9c4bb69e3b790b4a \
    https://repo1.maven.org/maven2/org/hipparchus/hipparchus-ode/5.0/hipparchus-ode-5.0.jar /opt/orekit/lib/
ADD --checksum=sha256:08f05fe27574ba4034490f49d8dbef2a4fb8c639b497e13b0e7d172524fb7128 \
    https://repo1.maven.org/maven2/org/hipparchus/hipparchus-fitting/5.0/hipparchus-fitting-5.0.jar /opt/orekit/lib/
ADD --checksum=sha256:6a4e4a5ee22bc49a8a13a6f2fc0c0f8629484a22943a2435f6a09582e1a04047 \
    https://repo1.maven.org/maven2/org/hipparchus/hipparchus-optim/5.0/hipparchus-optim-5.0.jar /opt/orekit/lib/
ADD --checksum=sha256:5a6200d0e578cf4deb886acb5ecf24fbd8ad845775fc1efc16ce3aa2a8f0e910 \
    https://repo1.maven.org/maven2/org/hipparchus/hipparchus-filtering/5.0/hipparchus-filtering-5.0.jar /opt/orekit/lib/
ADD --checksum=sha256:cd42245ecc91e581d5b7d770930d08b75ff1d91e70f14a0193b2712c0a68dc93 \
    https://repo1.maven.org/maven2/org/hipparchus/hipparchus-stat/5.0/hipparchus-stat-5.0.jar /opt/orekit/lib/

COPY CorpusRunner.java RefsysTime.java /opt/fa/
RUN mkdir -p /opt/orekit/classes \
 && javac -encoding UTF-8 --release 21 -Xlint:all -Werror -cp '/opt/orekit/lib/*' \
      -d /opt/orekit/classes /opt/fa/CorpusRunner.java /opt/fa/RefsysTime.java \
 && chmod -R a+rX /opt/orekit /opt/fa

ENV FA_OREKIT_VERSION=14.0 \
    FA_OREKIT_COMMIT=884e7fdd3d818bbc119f72964bc22e58d46bd685 \
    FA_HIPPARCHUS_VERSION=5.0 \
    FA_HIPPARCHUS_COMMIT=3d7453207292e93c81fe737abb3a47491fa5a773 \
    LC_ALL=C.UTF-8 TZ=UTC
WORKDIR /opt/fa
USER nobody
# The default locale is pinned: Month's lower-case and capitalized names follow it (a Turkish
# locale gives "aprıl"), so the corpus must not depend on the host's settings.
ENTRYPOINT ["java", "-Duser.language=en", "-Duser.country=US", "-cp", "/opt/orekit/lib/*:/opt/orekit/classes", "CorpusRunner"]
