import { getAPI } from '@/utils';
import { useCallback, useEffect, useState } from 'react';

export default () => {
  const [setting, setSetting] = useState<{ [Key: string]: any }>({});

  const refresh = useCallback(async () => {
    const rsp = await getAPI('/settings/public');
    if (rsp != undefined) {
      setSetting(rsp.data);
      return rsp.data;
    }
  }, []);

  useEffect(() => {
    if (Object.keys(setting).length == 0) refresh();
  }, []);

  return {
    setting,
    refresh,
  };
};
