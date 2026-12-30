import { useMemo, useState, type ReactNode } from "react";
import { CaretDownIcon as CaretDown, CaretUpIcon as CaretUp } from "@phosphor-icons/react";
import { usePagedList } from "../../lib/usePagedList";
import { ActionMenu, type ActionMenuItem } from "../ui/action-menu";
import { EmptyState, type EmptyStateProps } from "../ui/empty-state";
import { ICON_SIZE } from "../ui/icon";
import { Pagination } from "../ui/pagination";
import { Table } from "../ui/table";

export interface DataColumn<Row> {
  key: string;
  header: ReactNode;
  render: (row: Row) => ReactNode;
  /** Makes the column sortable: the header becomes a button that orders the rows ascending, then descending. */
  compare?: (left: Row, right: Row) => number;
  /** The first column names the row for a screen reader: it is a row header (`th`) rather than a cell. */
  rowHeader?: boolean;
  /** For figures: right-aligned, in tabular numbers. */
  numeric?: boolean;
}

interface Props<Row> {
  columns: DataColumn<Row>[];
  rows: Row[];
  rowKey: (row: Row) => string;
  /** The actions column on the right: the items of the row's menu, or none for a row that has no action. Leave out for a table without one. */
  actions?: (row: Row) => ActionMenuItem[] | null;
  actionsLabel?: (row: Row) => string;
  className?: string;
  /** What the table shows with no rows. */
  empty: EmptyStateProps;
  /** A new value sends the table back to its first page: pass what filters the rows. */
  pageKey?: string;
  rowClassName?: (row: Row) => string | undefined;
}

/**
 * A data table: columns with optional sort, a header that stays in view, a row that lights on hover, an actions column on
 * the right through the action menu, an empty state in place of the rows, and the pages. Rows arrive already filtered.
 */
export function DataTable<Row>({ actions, actionsLabel, className, columns, empty, pageKey = "", rowClassName, rowKey, rows }: Props<Row>) {
  const [sort, setSort] = useState<{ key: string; direction: 1 | -1 } | null>(null);
  const ordered = useMemo(() => {
    const column = columns.find((entry) => entry.key === sort?.key);
    if (!column?.compare || !sort) return rows;
    const compare = column.compare;
    return [...rows].sort((left, right) => compare(left, right) * sort.direction);
  }, [columns, rows, sort]);
  const paging = usePagedList(ordered, `${pageKey}:${sort?.key ?? ""}:${sort?.direction ?? 0}`);
  if (!rows.length) return <EmptyState {...empty} />;
  const toggle = (key: string) => setSort((now) => (now?.key === key ? (now.direction === 1 ? { key, direction: -1 } : null) : { key, direction: 1 }));
  return <>
    <Table className={className}>
      <thead><tr>
        {columns.map((column) => {
          const active = sort?.key === column.key ? sort : null;
          return <th aria-sort={column.compare ? (active ? (active.direction === 1 ? "ascending" : "descending") : "none") : undefined} className={column.numeric ? "rm-table-number" : undefined} key={column.key} scope="col">
            {column.compare
              ? <button className="rm-table-sort" onClick={() => toggle(column.key)} type="button">{column.header}{active ? (active.direction === 1 ? <CaretUp size={ICON_SIZE.sm} /> : <CaretDown size={ICON_SIZE.sm} />) : null}</button>
              : column.header}
          </th>;
        })}
        {actions ? <th scope="col"><span className="sr-only">Actions</span></th> : null}
      </tr></thead>
      <tbody>{paging.rows.map((row) => {
        const items = actions?.(row) ?? null;
        return <tr className={rowClassName?.(row)} key={rowKey(row)}>
          {columns.map((column) => column.rowHeader
            ? <th className={column.numeric ? "rm-table-number" : undefined} key={column.key} scope="row">{column.render(row)}</th>
            : <td className={column.numeric ? "rm-table-number" : undefined} key={column.key}>{column.render(row)}</td>)}
          {actions ? <td>{items?.length ? <ActionMenu items={items} label={actionsLabel?.(row) ?? "Actions"} /> : null}</td> : null}
        </tr>;
      })}</tbody>
    </Table>
    <Pagination {...paging.props} />
  </>;
}
