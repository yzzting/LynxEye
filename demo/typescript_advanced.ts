// Test advanced TypeScript features

// Generic function
function genericFunction<T>(item: T, key: keyof T): any {
    return item[key];
}

// Function with optional and readonly parameters
function advancedParams(
    required: string,
    optional?: number,
    readonly: readonly string[],
    callback: (error: Error | null, result?: any) => void
): void {
    if (callback) {
        callback(null, required + (optional || 0));
    }
}

// Class with methods
class Calculator {
    private result: number = 0;

    constructor(initialValue: number = 0) {
        this.result = initialValue;
    }

    // Method with typed parameters
    add(a: number, b: number): number {
        this.result = a + b;
        return this.result;
    }

    // Async method
    async asyncAdd(a: number, b: number): Promise<number> {
        return new Promise(resolve => {
            setTimeout(() => {
                resolve(a + b);
            }, 100);
        });
    }

    // Method with complex logic
    complexOperation<T extends number>(values: T[]): T {
        let result: T = values[0];

        for (let i = 1; i < values.length; i++) {
            if (values[i] > result) {
                result = values[i];
            } else if (values[i] < result) {
                result = values[i] * 2;
            }
        }

        return result;
    }
}

// Function overloads
function process(value: string): string;
function process(value: number): number;
function process(value: string | number): string | number {
    if (typeof value === 'string') {
        return value.toUpperCase();
    } else {
        return value * 2;
    }
}

// Destructuring in parameters
const destructuringFunction = ({
    name,
    age = 25,
    skills = []
}: {
    name: string;
    age?: number;
    skills?: string[];
}): string => {
    return `${name} (${age}) - Skills: ${skills.join(', ')}`;
};