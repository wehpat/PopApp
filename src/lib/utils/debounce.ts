export interface DebouncedFunction<T extends (...args: never[]) => void> {
    (...args: Parameters<T>): void;
    cancel: () => void;
}

export function debounce<T extends (...args: never[]) => void>(
    fn: T,
    delayMs = 350
): DebouncedFunction<T> {
    let timer: ReturnType<typeof setTimeout> | undefined;

    const debounced = (...args: Parameters<T>) => {
        if (timer !== undefined) {
            clearTimeout(timer);
        }
        timer = setTimeout(() => {
            timer = undefined;
            fn(...args);
        }, delayMs);
    };

    debounced.cancel = () => {
        if (timer !== undefined) {
            clearTimeout(timer);
            timer = undefined;
        }
    };

    return debounced;
}