// Validation test - cases where we know exact expected results

// Case 1: Simple function - should be CCN=1, NLOC=3, Param=2
function simpleFunction(a, b) {
    return a + b;
}

// Case 2: Function with one if - should be CCN=2, NLOC=4, Param=1
function oneIf(x) {
    if (x > 0) {
        return x;
    }
    return 0;
}

// Case 3: Function with if-else - should be CCN=3, NLOC=5, Param=1
function ifElse(x) {
    if (x > 0) {
        return x;
    } else {
        return 0;
    }
}

// Case 4: Function with for loop - should be CCN=2, NLOC=4, Param=1
function forLoop(items) {
    for (let i = 0; i < items.length; i++) {
        console.log(items[i]);
    }
}

// Case 5: Function with && operator - should be CCN=2, NLOC=2, Param=2
function andOperator(a, b) {
    return a && b;
}

// Case 6: Function with complex logic - CCN=1 + logical ops count
function complexLogic(a, b, c, d) {
    return (a && b) || c && d; // Base 1 + 3 ops = 4
}

// Case 7: Function with many parameters - should be CCN=1, NLOC=2, Param=8
function manyParams(a, b, c, d, e, f, g, h) {
    return a + b + c + d + e + f + g + h;
}

// Case 8: Function with no parameters
function noParams() {
    return 42;
}

// Case 9: Function with comments - NLOC should exclude comments
function withComments(param) {
    // Single line comment
    let result = param * 2; /* inline comment */
    /*
     * Multi-line comment
     * spanning multiple lines
     */
    return result; // end comment
}

// Case 10: One-liner function
function oneLiner() { return 42; }