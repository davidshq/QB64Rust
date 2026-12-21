' TEST: check-fail
' Spec language/shared-records, "The REF TYPE block", scenario "With the feature off": with no $EXTENSIONS
' line, REF TYPE and _REF TYPE are errors that name the line that turns the words on.
REF TYPE City
    cash AS LONG
END TYPE
_REF TYPE Army
    men AS LONG
END TYPE
