## Process this file with automake to produce Makefile.in
## Copyright: Sámediggi/Divvun/UiT
## Licence: GPL v3+

# Uncomment and list here (space separated) all test scripts that should be run:
TESTS=

# Add local yaml test runners here:
YAML_TEST_RUNNERS=
# Specify other shell scripts here to make sure they are included in the distro
# even though spellers are disabled:
OTHER_TEST_RUNNERS=

# Only test spellers if we build spellers:
if WANT_SPELLERS
OTHER_TEST_RUNNERS+=accept-reject.sh suggestions.sh never-suggested.sh no-hyphen.sh \
                    suggestion-scores.sh
endif # WANT_SPELLERS

# List tests that are presently (expected) failures here (in addition to above),
# ie things that should be fixed *later*, but is not critical at the moment:
#
# test-speller-variants.sh comes from giella-core. It wants the correction among the first
# five suggestions for 75 % of typos.tsv. That cannot be: a third of the mistakes in the list
# are other English words, such as were for where. suggestion-scores.sh does this test.
XFAIL_TESTS=test-speller-variants.sh

EXTRA_DIST=accept-reject.tsv suggestions.tsv never-suggested.tsv no-hyphen.tsv scores.json \
           typing-slips.tsv typing-scores.json \
           typos.tsv typos-US.tsv typos-001.tsv \
           desktopspeller-gt-norm-yamls

include $(top_srcdir)/../giella-core/am-shared/tools-spellcheckers-test-include.am
include $(top_srcdir)/../giella-core/am-shared/devtest-include.am

clean-local:
	rm -rf speller-score
