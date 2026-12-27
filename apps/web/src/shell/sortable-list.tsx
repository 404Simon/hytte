import {
  closestCenter,
  DndContext,
  type DragEndEvent,
  KeyboardSensor,
  PointerSensor,
  type UniqueIdentifier,
  useSensor,
  useSensors,
} from "@dnd-kit/core";
import {
  arrayMove,
  SortableContext,
  sortableKeyboardCoordinates,
  useSortable,
  verticalListSortingStrategy,
} from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import { GripVertical } from "lucide-react";
import type { ReactNode } from "react";

import { fill, useTexts } from "../texts";
import { RowButton } from "./row-button";

interface Item<Id> {
  id: Id;
  name: string;
}

interface Props<Id> {
  items: Item<Id>[];
  onSort: (ids: Id[]) => void;
  children: ReactNode;
}

export function SortableList<Id extends UniqueIdentifier>({ items, onSort, children }: Props<Id>) {
  const { sidebar } = useTexts();
  const sensors = useSensors(
    useSensor(PointerSensor),
    useSensor(KeyboardSensor, { coordinateGetter: sortableKeyboardCoordinates }),
  );
  const indexOf = (wanted: UniqueIdentifier) => items.findIndex(({ id }) => id === wanted);

  function sort({ active, over }: DragEndEvent) {
    if (over === null || over.id === active.id) return;
    onSort(arrayMove(items, indexOf(active.id), indexOf(over.id)).map(({ id }) => id));
  }

  function announce({ active, over }: Pick<DragEndEvent, "active"> & Partial<DragEndEvent>) {
    return fill(sidebar.position, {
      name: items[indexOf(active.id)]?.name ?? "",
      position: String(indexOf((over ?? active).id) + 1),
    });
  }

  return (
    <DndContext
      sensors={sensors}
      collisionDetection={closestCenter}
      modifiers={[({ transform }) => ({ ...transform, x: 0 })]}
      accessibility={{
        announcements: {
          onDragStart: announce,
          onDragOver: announce,
          onDragEnd: announce,
          onDragCancel: ({ active }) => announce({ active }),
        },
        screenReaderInstructions: { draggable: sidebar.instructions },
      }}
      onDragEnd={sort}
    >
      <SortableContext items={items} strategy={verticalListSortingStrategy}>
        {children}
      </SortableContext>
    </DndContext>
  );
}

export function useSortableRow({ id, name }: Item<UniqueIdentifier>) {
  const { sidebar } = useTexts();
  const {
    setNodeRef,
    setActivatorNodeRef,
    attributes,
    listeners,
    transform,
    transition,
    isDragging,
  } = useSortable({ id, attributes: { roleDescription: sidebar.draggable } });
  return {
    row: {
      ref: setNodeRef,
      style: {
        position: "relative" as const,
        zIndex: isDragging ? 1 : undefined,
        transform: CSS.Translate.toString(transform),
        transition,
      },
    },
    handle: (
      <RowButton
        ref={setActivatorNodeRef}
        aria-label={fill(sidebar.move, { name })}
        style={{ cursor: "grab", touchAction: "none" }}
        {...attributes}
        {...listeners}
      >
        <GripVertical size={16} />
      </RowButton>
    ),
  };
}
