/*
 * Multi-line comment function
 * This function has a lot of comments
 * and various edge cases for NLOC calculation
 */
function commentedFunction(param1) {
    // This is a single line comment
    let result = param1; /* Inline comment */

    /*
     * This is a multi-line comment
     * spanning multiple lines
     * inside the function
     */

    if (result > 0) {
        // Positive result
        return result * 2; // Double it
    }

    /* Another
    multi-line
    comment */
    return result;
}

// Function with only comments (edge case)
function emptyFunction() {
    // This function does nothing
    /* Still does nothing */
}

// One-liner function
function oneLiner() { return 42; }

// Function with complex ternary
function ternaryExample(value) {
    return value > 10
        ? value * 2
        : value < 5
            ? value / 2
            : value + 1;
}

// Function with logical expressions
function logicalExample(a, b, c, d, e, f) {
    return (a && b) || (c && d) && (e || f);
}

// Function with switch and many cases
function extensiveSwitch(type) {
    switch (type) {
        case 'A':
            return 'Apple';
        case 'B':
            return 'Banana';
        case 'C':
            return 'Cherry';
        case 'D':
            return 'Date';
        case 'E':
            return 'Elderberry';
        case 'F':
            return 'Fig';
        case 'G':
            return 'Grape';
        default:
            return 'Unknown';
    }
}