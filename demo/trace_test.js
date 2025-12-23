// Test file for dynamic analysis

function add(a, b) {
  return a + b;
}

function subtract(a, b) {
  return a - b;
}

function calculate(x, y, operation) {
  if (operation === 'add') {
    return add(x, y);
  } else if (operation === 'subtract') {
    return subtract(x, y);
  } else {
    // This branch is never executed in our test
    console.log('Unknown operation');
    return 0;
  }
}

function unusedFunction() {
  // This function is never called
  console.log('I am never called');
  return 42;
}

// Main execution - only tests add operation
const result1 = calculate(10, 5, 'add');
console.log('10 + 5 =', result1);

const result2 = calculate(10, 5, 'subtract');
console.log('10 - 5 =', result2);

