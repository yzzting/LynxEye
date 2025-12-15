function complexFunction(value) {
    if (value > 10) {
        return value * 2;
    } else if (value < 5) {
        return value / 2;
    } else {
        return value + 1;
    }
}

function loopFunction(items) {
    for (let i = 0; i < items.length; i++) {
        if (items[i] > 0) {
            console.log(items[i]);
        }
    }
}

function switchFunction(type) {
    switch (type) {
        case 'A':
            return 'Type A';
        case 'B':
            return 'Type B';
        default:
            return 'Unknown';
    }
}