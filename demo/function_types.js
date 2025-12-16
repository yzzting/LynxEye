// Test different function types and parameter patterns

// Function declaration
function standardFunction(param1, param2, param3) {
    return param1 + param2 + param3;
}

// Function expression with many parameters
const functionWithManyParams = function(
    param1,
    param2,
    param3,
    param4,
    param5,
    param6
) {
    return param1 + param2 + param3 + param4 + param5 + param6;
};

// Arrow function with destructuring
const arrowFunction = ({ a, b, c }) => {
    return a + b + c;
};

// Default parameters
function defaultParams(a = 1, b = 2, c = 3) {
    return a + b + c;
}

// Rest parameters
function restParams(...args) {
    return args.reduce((sum, val) => sum + val, 0);
}

// Mixed parameters
function mixedParams(required, optional = 5, ...rest) {
    return required + optional + rest.length;
}

// Immediately invoked function expression (IIFE)
const result = (function(x) {
    return x * 2;
})(10);

// Anonymous arrow function
const anonymous = (x) => x * x;