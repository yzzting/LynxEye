// Test different loop types
function forLoopExample(items) {
    for (let i = 0; i < items.length; i++) {
        if (items[i] > 0) {
            console.log(items[i]);
        }
    }
}

function whileLoopExample(condition) {
    let i = 0;
    while (i < 10) {
        if (condition(i)) {
            i++;
            continue;
        }
        i++;
    }
}

function doWhileExample() {
    let result = 0;
    do {
        result++;
        if (result > 5) {
            break;
        }
    } while (result < 10);
    return result;
}

function forInExample(obj) {
    for (let key in obj) {
        if (obj.hasOwnProperty(key)) {
            console.log(key, obj[key]);
        }
    }
}

// Nested loops
function nestedLoops(matrix) {
    for (let i = 0; i < matrix.length; i++) {
        for (let j = 0; j < matrix[i].length; j++) {
            if (matrix[i][j] > 0) {
                return matrix[i][j];
            }
        }
    }
}