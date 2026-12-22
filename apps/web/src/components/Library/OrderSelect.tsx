import { LuChevronDown } from "react-icons/lu";
import { useSearchParams } from "react-router-dom";

type OrderSelectProps<T extends string> = { orders: Record<T, string> };

/** The order in the page's address, or the first one. */
export function useOrder<T extends string>(orders: Record<T, string>): T {
  const [params] = useSearchParams();
  const wanted = params.get("order") as T;
  return wanted in orders ? wanted : (Object.keys(orders)[0] as T);
}

export function OrderSelect<T extends string>({ orders }: OrderSelectProps<T>) {
  const [, setParams] = useSearchParams();
  const order = useOrder(orders);
  return (
    <label className="chip relative gap-0 pr-2">
      Sort:
      <select
        className="cursor-pointer appearance-none bg-surface pr-5 pl-1 focus:outline-none"
        value={order}
        onChange={(event) => setParams({ order: event.currentTarget.value }, { replace: true })}
      >
        {Object.entries<string>(orders).map(([value, label]) => (
          <option key={value} value={value}>
            {label}
          </option>
        ))}
      </select>
      <LuChevronDown className="pointer-events-none absolute right-2 size-4" aria-hidden />
    </label>
  );
}
