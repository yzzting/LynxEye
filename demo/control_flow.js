// Test various control flow structures
function complexControlFlow(x, y, z) {
    // Multiple nested if-else
    if (x > 0) {
        if (y > 0) {
            return x + y;
        } else {
            return x - y;
        }
    } else if (x < 0) {
        return x * y;
    } else {
        if (z > 0) {
            return z;
        }
    }
}

// Try-catch with nested logic
function errorHandling(data) {
    try {
        if (data) {
            return JSON.parse(data);
        }
    } catch (error) {
        if (error.code === 'PARSE_ERROR') {
            return null;
        } else {
            throw error;
        }
    }
}

// Multiple switch cases
function switchExample(value) {
    switch (value) {
        case 'a':
            return 1;
        case 'b':
            return 2;
        case 'c':
            return 3;
        default:
            return 0;
    }
}

// Logical operators chaining
function logicalOperators(a, b, c, d) {
    return a && b || c && d;
}