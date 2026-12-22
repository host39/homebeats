import { type DragEvent, useRef } from "react";

/**
 * Dragging rows of a list with the mouse: spread the result for a row's place on the row.
 * Keyboards and touch need buttons beside it.
 */
export function useReorder(move: (from: number, to: number) => void) {
  const from = useRef<number>(undefined);
  return (index: number) => ({
    draggable: true,
    onDragStart: (event: DragEvent) => {
      from.current = index;
      event.dataTransfer.effectAllowed = "move";
    },
    onDragOver: (event: DragEvent) => {
      if (from.current !== undefined) event.preventDefault();
    },
    onDrop: (event: DragEvent) => {
      if (from.current === undefined) return;
      event.preventDefault();
      if (from.current !== index) move(from.current, index);
      from.current = undefined;
    },
    onDragEnd: () => {
      from.current = undefined;
    },
  });
}
