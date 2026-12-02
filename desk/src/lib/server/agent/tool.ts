import { z } from 'zod';

/** A tool Nomi can call: its schema goes to the model, its input is checked before `run`. */
export type DeskTool<S extends z.ZodType = z.ZodType> = {
	name: string;
	description: string;
	inputSchema: S;
	run: (input: z.infer<S>) => Promise<string>;
};

export const tool = <S extends z.ZodType>(t: DeskTool<S>): DeskTool<S> => t;

/** The JSON Schema the gateway sends to the model. */
export function toolSchema(t: DeskTool) {
	const { $schema: _s, ...schema } = z.toJSONSchema(t.inputSchema, { io: 'input' }) as Record<string, unknown>;
	return { name: t.name, description: t.description, input_schema: schema };
}
