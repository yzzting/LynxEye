// TypeScript utility functions for dynamic analysis testing

interface User {
  name: string;
  age: number;
  email?: string;
}

type GreetingStyle = 'formal' | 'casual';

export function greet(user: User, style: GreetingStyle = 'casual'): string {
  if (style === 'formal') {
    return `Good day, ${user.name}.`;
  }
  return `Hey ${user.name}!`;
}

export function isAdult(user: User): boolean {
  return user.age >= 18;
}

export function formatUser(user: User): string {
  const parts: string[] = [user.name];
  if (user.email) {
    parts.push(`<${user.email}>`);
  }
  return parts.join(' ');
}

// This function is never called (dead code)
export function unusedHelper(): void {
  console.log('This should never execute');
}

