// utils.js

function add(a, b) {
  return a + b;
}

function subtract(a, b) {
  return a - b;
}

function unusedHelper() {
  // I am never called
  console.log('I am never called');
  return 42;
}

module.exports = { add, subtract, unusedHelper };

