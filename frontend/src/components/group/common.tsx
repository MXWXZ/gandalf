import { Columns } from '@/components/table/column';

export const GroupColumns: Columns = (intl) => [
  {
    title: intl.get('tables.name'),
    dataIndex: 'name',
    tooltip: intl.get('pages.group.name.tip'),
    fieldProps: {
      maxLength: 32,
    },
    formItemProps: {
      rules: [{ required: true }],
    },
  },
  {
    title: intl.get('tables.note'),
    dataIndex: 'note',
    valueType: 'textarea',
    fieldProps: {
      showCount: true,
      maxLength: 256,
    },
  },
];
