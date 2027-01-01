## Process this file with automake to produce Makefile.in
## Copyright: Sámediggi/Divvun/UiT
## Licence: GPL v3+

######## Test targets: ###########

# gtgramtool runs the yaml files, and the shell runs the others:
TEST_EXTENSIONS=.sh

if WANT_GRAMCHECK

# List here (space separated) all tests to be run as part of make check:
TESTS=sentences.sh

# List tests that are presently (expected) failures here, ie things that should
# be fixed *later*, but is not critical at the moment:
XFAIL_TESTS=

EXTRA_DIST=sentences.sh.in words.txt agreement.txt verbs.txt other.txt formal.txt realistic.txt

endif # WANT_GRAMCHECK

#### Do NOT edit below here: ####
include $(top_srcdir)/../giella-core/am-shared/tools-grammarcheckers-tests-dir-include.am
include $(top_srcdir)/../giella-core/am-shared/devtest-include.am

clean-local:
	rm -rf grammar-score
