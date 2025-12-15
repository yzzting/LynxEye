function calculateTotal(items: number[]): number {
    let total = 0;
    for (const item of items) {
        total += item.price;
    }
    return total;
}

const calculateTax = (amount: number, rate: number): number => {
    return amount * rate;
};

class Calculator {
    private result: number = 0;

    add(a: number, b: number): number {
        return a + b;
    }

    subtract(a: number, b: number): number {
        return a - b;
    }
}