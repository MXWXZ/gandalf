import { GlobalState } from './app';
import { UserLevel } from './utils';

export default function (initialState: GlobalState) {
  if (initialState == undefined) return UserLevel.Guest;
  else return initialState.level;
}
