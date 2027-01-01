## Process this file with automake to produce Makefile.in
## Copyright: Sámediggi/Divvun/UiT
## Licence: GPL v3+

# Subdirs in build order:
SUBDIRS = filters weights neural . test

include $(srcdir)/Makefile.mod-spellcheckers.am
include $(srcdir)/Makefile.mod-fstbased.am
include $(srcdir)/Makefile.mod-desktop.am
include $(srcdir)/Makefile.mod-desktop-hfst.am
include $(srcdir)/Makefile.mod-mobile.am
include $(srcdir)/Makefile.mod-mobile-hfst.am
include $(top_srcdir)/../giella-core/am-shared/tools-spellcheckers-dir-include.am
include $(top_srcdir)/../giella-core/am-shared/devtest-include.am

CLEANFILES+=$(AREA_WORDS_FILES)

# The tests in giella-core look for the spellers of the areas under the three-letter code.
if WANT_SPELLERS
if CAN_HFST
AREA_TEST_ZHFST_FILES=$(AREAS:%=$(GTLANG)-%.zhfst)
noinst_DATA+=$(AREA_TEST_ZHFST_FILES)
CLEANFILES+=$(AREA_TEST_ZHFST_FILES)

$(AREA_TEST_ZHFST_FILES): $(GTLANG)-%.zhfst: $(GTLANG2)-%.zhfst
	$(AM_V_GEN)ln -f $< $@

# The same spellers for phones, in archives without compression. giella-core only makes the one
# for all spellings. The name before -mobile.zhfst is the language tag of the package.
if WANT_HFST_MOBILE_SPELLER
AREA_MOBILE_ZHFST_FILES=$(AREAS:%=$(GTLANG2)-%-mobile.zhfst)
mobilespeller_DATA+=$(AREA_MOBILE_ZHFST_FILES)
CLEANFILES+=$(AREA_MOBILE_ZHFST_FILES)

$(AREA_MOBILE_ZHFST_FILES): %-mobile.zhfst: %.zhfst
	$(AM_V_at)rm -f $@
	$(AM_V_ZIP)cd build/$< && $(ZIP) $(MOB_ZIPFLAGS) ../../$@ *
endif # WANT_HFST_MOBILE_SPELLER
endif # CAN_HFST
endif # WANT_SPELLERS
