// This is a function with comments
function testWithComments(param1) {
    // This line should not count in NLOC
    let result = param1 + 1; /* This comment should not count */

    /*
     * Multi-line comment
     * that spans multiple lines
     * should not count
     */

    return result; // End line comment
    /* Final comment */
}

function simpleFunction() {
    // Simple function without much logic
    return true;
}