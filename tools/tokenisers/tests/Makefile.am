## Process this file with automake to produce Makefile.in
## Copyright: Sámediggi/Divvun/UiT
## Licence: GPL v3+

######## Test targets: ###########

if WANT_TOKENISERS

# List here (space separated) all tests
TESTS=tokenise.sh

# List tests that are presently (expected) failures here, ie things that should
# be fixed *later*, but is not critical at the moment:
XFAIL_TESTS=

EXTRA_DIST=tokenise.sh tokenise.input.txt tokenise.expected.txt

endif # WANT_TOKENISERS

#### Do NOT edit below here: ####
include $(top_srcdir)/../giella-core/am-shared/tools-tokenisers-tests-dir-include.am
include $(top_srcdir)/../giella-core/am-shared/devtest-include.am
