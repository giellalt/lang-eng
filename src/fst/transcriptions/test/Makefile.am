## Process this file with automake to produce Makefile.in
## Copyright: Sámediggi/Divvun/UiT
## Licence: GPL v3+

TESTS=

EXTRA_DIST=run-transcriptor-genyaml-testcases.sh $(wildcard $(srcdir)/*.gen.yaml)

AM_TESTS_ENVIRONMENT=export GIELLA_CORE=$(GIELLA_CORE) ;

if CAN_HFST
if CAN_YAML_TEST
if WANT_TRANSCRIPTORS
TESTS+=run-transcriptor-genyaml-testcases.sh
endif # WANT_TRANSCRIPTORS
endif # CAN_YAML_TEST
endif # CAN_HFST

include $(top_srcdir)/../giella-core/am-shared/devtest-include.am
