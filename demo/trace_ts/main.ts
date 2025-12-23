// TypeScript main entry point for dynamic analysis testing

import { greet, isAdult, formatUser } from './utils';

interface User {
  name: string;
  age: number;
  email?: string;
}

const users: User[] = [
  { name: 'Alice', age: 25, email: 'alice@example.com' },
  { name: 'Bob', age: 17 },
  { name: 'Charlie', age: 30, email: 'charlie@example.com' },
];

function processUsers(userList: User[]): void {
  for (const user of userList) {
    const greeting = greet(user, 'casual');
    console.log(greeting);

    if (isAdult(user)) {
      console.log(`  ${formatUser(user)} is an adult`);
    } else {
      console.log(`  ${user.name} is a minor`);
    }
  }
}

// Main execution
console.log('=== Processing Users ===');
processUsers(users);

// Test formal greeting
console.log('\n=== Formal Greeting ===');
console.log(greet(users[0], 'formal'));

