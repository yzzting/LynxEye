// main.js

const { add, subtract } = require('./utils.js');

// Only use add and subtract, do not use unusedHelper
const result1 = add(10, 5);
console.log('10 + 5 =', result1);

const result2 = subtract(10, 5);
console.log('10 - 5 =', result2);

