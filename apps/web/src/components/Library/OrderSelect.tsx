import { ChipSelect } from "@web/components/Form/ChipSelect";
import { useSearchParams } from "react-router-dom";

/** The order in the page's address, or the first one. */
export function useOrder<T extends string>(orders: Record<T, string>): T {
  const [params] = useSearchParams();
  const wanted = params.get("order") as T;
  return wanted in orders ? wanted : (Object.keys(orders)[0] as T);
}

export function OrderSelect<T extends string>({ orders }: { orders: Record<T, string> }) {
  const [, setParams] = useSearchParams();
  const order = useOrder(orders);
  return (
    <ChipSelect
      label="Sort"
      before={<span className="max-lg:hidden">Sort:</span>}
      options={orders}
      value={order}
      on={order !== Object.keys(orders)[0]}
      onChange={(order) =>
        setParams(
          (params) => {
            params.set("order", order);
            return params;
          },
          { replace: true }
        )
      }
    />
  );
}
