import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

interface UserCfg {
    num1: number;
    num2: number;
    dot_size: number;
    num4: number;

    key_switch: number;
    key_modify: number;
    key_recover: number;
}

// ============================================
// 键盘事件处理
// ============================================
let activeKeyInput: HTMLElement | null = null;
const keyInputs: (HTMLElement | null)[] = [
    document.getElementById('keyInput1'),
    document.getElementById('keyInput2'),
    document.getElementById('keyInput3')
];

// 为每个按键输入框添加事件监听
keyInputs.forEach(input => {
    if (input) {
        input.addEventListener('click', function() {
            activateKeyInput(input);
        });
        
        input.addEventListener('focus', function() {
            activateKeyInput(input);
        });
    }
});

// 激活按键输入框
function activateKeyInput(input: HTMLElement) {
    // 移除所有按键输入框的活动状态
    keyInputs.forEach(inp => {
        if (inp) inp.classList.remove('active');
    });
    
    // 设置当前输入框为活动状态
    input.classList.add('active');
    activeKeyInput = input;
    
    // 如果输入框为空，显示等待提示
    if (!input.textContent?.trim()) {
        input.textContent = '等待按键...';
        input.classList.remove('empty');
    }
    
    // 确保数字输入框没有焦点
    const numInputs = [
        document.getElementById('numInput1'),
        document.getElementById('numInput2'),
        document.getElementById('numInput3'),
        document.getElementById('numInput4')
    ];
    
    numInputs.forEach(inp => {
        if (inp) inp.blur();
    });
}

// 处理特殊键的显示名称
function getDisplayNameForKey(key: string, keyCode: number) {
    // 特殊按键的显示名称
    const specialKeys: Record<string, string> = {
        ' ': 'Space',
        'Control': 'Ctrl',
        'Alt': 'Alt',
        'Shift': 'Shift',
        'Escape': 'Esc',
        'Enter': 'Enter',
        'Tab': 'Tab',
        'Backspace': 'Backspace',
        'CapsLock': 'CapsLock',
        'Meta': 'Meta',
        'ContextMenu': 'ContextMenu',
        'ArrowLeft': '←',
        'ArrowRight': '→',
        'ArrowUp': '↑',
        'ArrowDown': '↓',
    };
    
    // 首先检查特殊键
    if (specialKeys[key]) {
        return specialKeys[key];
    }
    
    // 对于单个字符的键，直接显示
    if (key.length === 1) {
        return key.toUpperCase();
    }
    
    // 对于其他键，使用 keycode 查找
    return keycodeToKeyname(keyCode);
}

// 全局键盘事件监听器
document.addEventListener('keydown', function(e) {
    // 如果活动的是按键输入框
    if (activeKeyInput) {
        // 阻止默认行为
        e.preventDefault();
        
        // 获取按键信息
        const key = e.key;
        const keyCode = e.keyCode || e.which;
        
        // 获取显示名称
        const displayName = getDisplayNameForKey(key, keyCode);
        
        // 保存键码到 data 属性
        activeKeyInput.dataset.keycode = keyCode.toString();
        
        // 更新按键输入框内容
        activeKeyInput.textContent = displayName;
        activeKeyInput.classList.remove('empty');
        
        // 移除活动状态并失去焦点
        activeKeyInput.classList.remove('active');
        activeKeyInput.blur();
        activeKeyInput = null;
    }
    
    // 如果按下ESC键，取消所有活动状态
    if (e.key === 'Escape') {
        keyInputs.forEach(input => {
            if (input) {
                input.classList.remove('active');
                if (!input.textContent?.trim()) {
                    input.textContent = '';
                    input.classList.add('empty');
                }
                input.blur();
            }
        });
        activeKeyInput = null;
    }
});

// ============================================
// 数字输入功能逻辑
// ============================================
const numInputs: (HTMLInputElement | null)[] = [
    document.getElementById('numInput1') as HTMLInputElement,
    document.getElementById('numInput2') as HTMLInputElement,
    document.getElementById('numInput3') as HTMLInputElement,
    document.getElementById('numInput4') as HTMLInputElement
];

// 为每个数字输入框添加事件监听
numInputs.forEach(input => {
    if (!input) return;
    
    // 输入事件
    input.addEventListener('input', function(_e) {
        handleNumberInputChange(this as HTMLInputElement);
    });
    
    // 按键事件
    input.addEventListener('keydown', function(e) {
        handleNumberKeyPress(this as HTMLInputElement, e);
    });
    
    // 焦点事件
    input.addEventListener('focus', function(_e) {
        this.select();
        // 确保按键输入框没有活动状态
        keyInputs.forEach(inp => {
            if (inp) {
                inp.classList.remove('active');
                if (!inp.textContent?.trim()) {
                    inp.textContent = '';
                    inp.classList.add('empty');
                }
            }
        });
        activeKeyInput = null;
    });
    
    // 粘贴事件
    input.addEventListener('paste', function(e) {
        handleNumberPaste(this as HTMLInputElement, e);
    });
    
    // 鼠标滚轮事件（防止滚动改变数值）
    input.addEventListener('wheel', function(e) {
        e.preventDefault();
    });
});

// 处理数字输入变化
function handleNumberInputChange(input: HTMLInputElement) {
    let value = input.value;
    
    // 如果值为空，设置为0
    if (value === '') {
        input.value = '0';
        return;
    }
    
    // 转换为数字
    let numValue = parseInt(value, 10);
    
    // 检查是否为有效数字
    if (isNaN(numValue)) {
        input.value = '0';
        return;
    }
    
    // 限制在0-9之间
    if (numValue < 0) {
        input.value = '0';
    } else if (numValue > 9) {
        input.value = '9';
    } else {
        input.value = numValue.toString();
    }
    
    // 自动选中文本
    input.select();
}

// 处理数字输入按键事件
function handleNumberKeyPress(input: HTMLInputElement, event: KeyboardEvent) {
    // 允许控制键和导航键
    if (event.ctrlKey || event.altKey || event.metaKey) {
        return;
    }
    
    // 允许方向键、删除键、Tab键
    if (
        event.key === 'ArrowLeft' || 
        event.key === 'ArrowRight' || 
        event.key === 'ArrowUp' || 
        event.key === 'ArrowDown' ||
        event.key === 'Delete' ||
        event.key === 'Backspace' ||
        event.key === 'Tab' ||
        event.key === 'Enter'
    ) {
        return;
    }
    
    // 只允许数字键
    if (!/^[0-9]$/.test(event.key)) {
        event.preventDefault();
        return;
    }
    
    // 如果按下的数字键，直接替换当前值
    if (/^[0-9]$/.test(event.key)) {
        // 阻止默认行为，我们将手动处理
        event.preventDefault();
        
        // 设置输入框的值
        input.value = event.key;
        
        // 选中文本（可选，因为马上要失去焦点）
        input.select();
        
        // 让数字输入框失去焦点
        setTimeout(() => {
            input.blur();
        }, 50); // 小延迟确保值已更新
    }
}

// 处理数字粘贴事件
function handleNumberPaste(input: HTMLInputElement, event: ClipboardEvent) {
    // 阻止默认粘贴行为
    event.preventDefault();
    
    // 获取粘贴的文本
    const pastedText = (event.clipboardData || (window as any).clipboardData).getData('text');
    
    // 只取第一个字符，并检查是否为数字
    const firstChar = pastedText.charAt(0);
    
    if (/^[0-9]$/.test(firstChar)) {
        input.value = firstChar;
        
        // 选中文本（可选，因为马上要失去焦点）
        input.select();
        
        // 让数字输入框失去焦点
        setTimeout(() => {
            input.blur();
        }, 50); // 小延迟确保值已更新
    }
}

// 点击页面其他地方取消活动状态
document.addEventListener('click', function(e) {
    const target = e.target as HTMLElement;
    if (!target.classList.contains('key-input-box') && !target.classList.contains('number-input')) {
        keyInputs.forEach(input => {
            if (input) {
                input.classList.remove('active');
                if (!input.textContent?.trim()) {
                    input.textContent = '';
                    input.classList.add('empty');
                }
                // 让按键输入框失去焦点
                input.blur();
            }
        });
        activeKeyInput = null;
        
        // 让所有数字输入框也失去焦点
        numInputs.forEach(input => input && input.blur());
    }
});

// ============================================
// 从后端获取 UserCfg 并设置输入框
// ============================================
async function initializeInputsFromBackend() {
    try {
        // 调用Rust命令获取UserCfg
        const userCfg: UserCfg = await invoke('get_initai_values');
        console.log('从后端获取的 UserCfg:', userCfg);
        
        // 直接使用 UserCfg 对象设置数字输入框
        const numInput1 = document.getElementById('numInput1') as HTMLInputElement;
        const numInput2 = document.getElementById('numInput2') as HTMLInputElement;
        const numInput3 = document.getElementById('numInput3') as HTMLInputElement;
        const numInput4 = document.getElementById('numInput4') as HTMLInputElement;
        
        // 设置数字输入框的值，确保在0-9范围内
        const clampNum = (num: number) => Math.max(0, Math.min(9, num));
        
        if (numInput1) numInput1.value = clampNum(userCfg.num1).toString();
        if (numInput2) numInput2.value = clampNum(userCfg.num2).toString();
        if (numInput3) numInput3.value = clampNum(userCfg.dot_size).toString();
        if (numInput4) numInput4.value = clampNum(userCfg.num4).toString();
        
        // 设置按键输入框的值
        const keyInput1 = document.getElementById('keyInput1');
        const keyInput2 = document.getElementById('keyInput2');
        const keyInput3 = document.getElementById('keyInput3');
        
        // 使用前端的 keycodeToKeyname 函数转换 keycode 为键名
        if (keyInput1) {
            keyInput1.textContent = keycodeToKeyname(userCfg.key_switch);
            keyInput1.dataset.keycode = userCfg.key_switch.toString();
            keyInput1.classList.remove('empty');
        }
        if (keyInput2) {
            keyInput2.textContent = keycodeToKeyname(userCfg.key_modify);
            keyInput2.dataset.keycode = userCfg.key_modify.toString();
            keyInput2.classList.remove('empty');
        }
        if (keyInput3) {
            keyInput3.textContent = keycodeToKeyname(userCfg.key_recover);
            keyInput3.dataset.keycode = userCfg.key_recover.toString();
            keyInput3.classList.remove('empty');
        }
    } catch (error) {
        console.error('从后端获取初始值失败:', error);
        // 出错时使用默认值
        initializeInputsWithDefaults();
    }
}

// 使用默认值初始化（备用函数）
function initializeInputsWithDefaults() {
    // 设置数字输入框初始值为0
    const numInputs = [
        document.getElementById('numInput1') as HTMLInputElement,
        document.getElementById('numInput2') as HTMLInputElement,
        document.getElementById('numInput3') as HTMLInputElement,
        document.getElementById('numInput4') as HTMLInputElement
    ];
    
    numInputs.forEach(input => {
        if (input) input.value = '0';
    });
    
    // 设置按键输入框为空白
    const keyInputs = [
        document.getElementById('keyInput1'),
        document.getElementById('keyInput2'),
        document.getElementById('keyInput3')
    ];
    
    keyInputs.forEach(input => {
        if (input) {
            input.textContent = '';
            input.classList.add('empty');
        }
    });
}

// ============================================
// 保存数据函数
// ============================================
async function saveDataBeforeClose() {
    // 收集数字输入框的值
    const numInput1 = document.getElementById('numInput1') as HTMLInputElement;
    const numInput2 = document.getElementById('numInput2') as HTMLInputElement;
    const numInput3 = document.getElementById('numInput3') as HTMLInputElement;
    const numInput4 = document.getElementById('numInput4') as HTMLInputElement;

    const num1 = parseInt(numInput1.value) || 2;
    const num2 = parseInt(numInput2.value) || 2;
    const dot_size = parseInt(numInput3.value) || 3;
    const num4 = parseInt(numInput4.value) || 0;
    
    // 收集按键输入框的键码
    const keyInput1 = document.getElementById('keyInput1');
    const keyInput2 = document.getElementById('keyInput2');
    const keyInput3 = document.getElementById('keyInput3');
    
    // 从 data-keycode 属性获取键码，如果没有则尝试从显示的文本转换
    const getKeycodeFromInput = (input: HTMLElement | null) => {
        if (input && input.dataset.keycode) {
            return parseInt(input.dataset.keycode) || 0;
        }
        // 如果没有 data-keycode，尝试从显示的文本转换
        if (input && input.textContent && input.textContent.trim()) {
            return keynameToKeycode(input.textContent.trim());
        }
        return 0;
    };
    
    const key_switch = getKeycodeFromInput(keyInput1);
    const key_modify = getKeycodeFromInput(keyInput2);
    const key_recover = getKeycodeFromInput(keyInput3);
    
    // 构建 UserCfg 对象
    const user_cfg = {
        num1,
        num2,
        dot_size,
        num4,
        key_switch,
        key_modify,
        key_recover
    };
    
    console.log('收集到的 UserCfg:', user_cfg);
    
    try {
        // 调用Rust命令保存数据
        await invoke('save_input_data', { userCfg: user_cfg });
        return true;
    } catch (error) {
        console.error('保存数据失败:', error);
        return false;
    }
}

// ============================================
// 页面初始化
// ============================================
document.addEventListener('DOMContentLoaded', async function() {
    // 从后端获取初始值
    await initializeInputsFromBackend();
    
    const appWindow = getCurrentWindow();
    
    // 监听窗口关闭请求事件
    appWindow.listen('tauri://close-requested', async (_event) => {
        await saveDataBeforeClose();
        appWindow.close();
    });
});

// ============================================
// keycode 到键名的映射（前端实现）
// ============================================
const keycodeToKeyname = (keycode: number) => {
    const map: Record<number, string> = {
        // 数字键 0-9
        48: '0',
        49: '1',
        50: '2',
        51: '3',
        52: '4',
        53: '5',
        54: '6',
        55: '7',
        56: '8',
        57: '9',
        
        // 字母键 A-Z
        65: 'A', 66: 'B', 67: 'C', 68: 'D', 69: 'E',
        70: 'F', 71: 'G', 72: 'H', 73: 'I', 74: 'J',
        75: 'K', 76: 'L', 77: 'M', 78: 'N', 79: 'O',
        80: 'P', 81: 'Q', 82: 'R', 83: 'S', 84: 'T',
        85: 'U', 86: 'V', 87: 'W', 88: 'X', 89: 'Y',
        90: 'Z',
        
        // 功能键 F1-F12
        112: 'F1', 113: 'F2', 114: 'F3', 115: 'F4',
        116: 'F5', 117: 'F6', 118: 'F7', 119: 'F8',
        120: 'F9', 121: 'F10', 122: 'F11', 123: 'F12',
        
        // 特殊键
        8: 'Backspace', 9: 'Tab', 13: 'Enter',
        16: 'Shift', 17: 'Ctrl', 18: 'Alt',
        20: 'CapsLock', 27: 'Esc', 32: 'Space',
        33: 'PageUp', 34: 'PageDown', 35: 'End',
        36: 'Home', 37: 'ArrowLeft', 38: 'ArrowUp',
        39: 'ArrowRight', 40: 'ArrowDown',
        45: 'Insert', 46: 'Delete', 91: 'Meta',
        93: 'ContextMenu',
        
        // 小键盘数字
        96: 'Num0', 97: 'Num1', 98: 'Num2', 99: 'Num3',
        100: 'Num4', 101: 'Num5', 102: 'Num6', 103: 'Num7',
        104: 'Num8', 105: 'Num9',
        
        // 其他符号
        106: '*', 107: '+', 109: '-', 110: '.', 111: '/?',
        144: 'NumLock', 145: 'ScrollLock',
        186: ';', 187: '=', 188: ',', 189: '-',
        190: '.Del', 191: '/', 192: '`', 219: '[',
        220: '\\', 221: ']', 222: "'",
        
        // UserCfg 的默认值
        // 注意：这里重复了，map 会覆盖，但逻辑上没错
    };
    
    return map[keycode] || `KeyCode:${keycode}`;
};

// 键名到 keycode 的映射（用于保存时转换）
const keynameToKeycode = (keyname: string) => {
    const map: Record<string, number> = {
        '0': 48, '1': 49, '2': 50, '3': 51, '4': 52,
        '5': 53, '6': 54, '7': 55, '8': 56, '9': 57,
        
        'A': 65, 'B': 66, 'C': 67, 'D': 68, 'E': 69,
        'F': 70, 'G': 71, 'H': 72, 'I': 73, 'J': 74,
        'K': 75, 'L': 76, 'M': 77, 'N': 78, 'O': 79,
        'P': 80, 'Q': 81, 'R': 82, 'S': 83, 'T': 84,
        'U': 85, 'V': 86, 'W': 87, 'X': 88, 'Y': 89,
        'Z': 90,
        
        'F1': 112, 'F2': 113, 'F3': 114, 'F4': 115,
        'F5': 116, 'F6': 117, 'F7': 118, 'F8': 119,
        'F9': 120, 'F10': 121, 'F11': 122, 'F12': 123,
        
        'Backspace': 8, 'Tab': 9, 'Enter': 13,
        'Shift': 16, 'Ctrl': 17, 'Alt': 18,
        'CapsLock': 20, 'Esc': 27, 'Escape': 27, 'Space': 32,
        'PageUp': 33, 'PageDown': 34, 'End': 35,
        'Home': 36, 'ArrowLeft': 37, 'ArrowUp': 38,
        'ArrowRight': 39, 'ArrowDown': 40,
        'Insert': 45, 'Delete': 46, 'Meta': 91,
        
        '*': 106, '+': 107, '-': 109, '.': 110, '/?': 111,
        ';': 186, '=': 187, ',': 188, '.Del': 190, '/': 191,
        '`': 192, '[': 219, '\\': 220, ']': 221, "'": 222,
    };
    
    // 如果是 KeyCode:XXX 格式，提取数字
    if (keyname.startsWith('KeyCode:')) {
        const code = parseInt(keyname.substring(8), 10);
        if (!isNaN(code)) {
            return code;
        }
    }
    
    return map[keyname] || 0;
};
