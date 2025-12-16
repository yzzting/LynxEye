// Function declaration - should extract "simpleFunction"
function simpleFunction(param1, param2) {
    return param1 + param2;
}

// Function expression - should extract "funcExpression"
const funcExpression = function(a, b) {
    return a * b;
};

// Arrow function - should extract "arrowFunc"
const arrowFunc = (x, y) => {
    return x - y;
};

// Class methods - should extract "method1" and "method2"
class TestClass {
    method1() {
        return "method1";
    }

    method2(param) {
        return param.toUpperCase();
    }
}

// Immediately invoked function expression - should be "anonymous"
(function() {
    console.log("IIFE");
})();

// Function assigned to property
const obj = {
    propertyFunction: function() {
        return "property";
    }
};

// Arrow function with different syntax
const shortArrow = (x) => x * 2;