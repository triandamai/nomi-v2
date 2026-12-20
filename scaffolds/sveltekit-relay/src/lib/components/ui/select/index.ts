import { Select as SelectPrimitive } from 'bits-ui';
import Content from './select-content.svelte';
import Item from './select-item.svelte';
import Trigger from './select-trigger.svelte';

const Root = SelectPrimitive.Root;
const Group = SelectPrimitive.Group;
const GroupHeading = SelectPrimitive.GroupHeading;
const Portal = SelectPrimitive.Portal;

export {
	Root,
	Group,
	GroupHeading,
	Portal,
	Trigger,
	Content,
	Item,
	Root as Select,
	Group as SelectGroup,
	GroupHeading as SelectGroupHeading,
	Portal as SelectPortal,
	Trigger as SelectTrigger,
	Content as SelectContent,
	Item as SelectItem
};
