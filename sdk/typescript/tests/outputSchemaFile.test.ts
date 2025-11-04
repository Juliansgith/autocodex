import fs from "node:fs";
import { describe, expect, it } from "@jest/globals";

import { createOutputSchemaFile } from "../src/outputSchemaFile";

describe("createOutputSchemaFile", () => {
  it("returns empty cleanup function when schema is undefined", async () => {
    const result = await createOutputSchemaFile(undefined);

    expect(result.schemaPath).toBeUndefined();
    expect(typeof result.cleanup).toBe("function");

    // Cleanup should not throw
    await expect(result.cleanup()).resolves.toBeUndefined();
  });

  it("creates a temporary file with valid JSON schema", async () => {
    const schema = {
      type: "object",
      properties: {
        name: { type: "string" },
        age: { type: "number" },
      },
      required: ["name"],
    };

    const result = await createOutputSchemaFile(schema);

    try {
      expect(result.schemaPath).toBeDefined();
      expect(typeof result.schemaPath).toBe("string");

      // Verify file exists and contains the schema
      const fileContent = fs.readFileSync(result.schemaPath!, "utf8");
      const parsedContent = JSON.parse(fileContent);
      expect(parsedContent).toEqual(schema);
    } finally {
      await result.cleanup();
    }
  });

  it("cleans up the temporary file after cleanup is called", async () => {
    const schema = { type: "object", properties: {} };
    const result = await createOutputSchemaFile(schema);

    const schemaPath = result.schemaPath!;
    expect(fs.existsSync(schemaPath)).toBe(true);

    await result.cleanup();

    // File should be deleted
    expect(fs.existsSync(schemaPath)).toBe(false);
  });

  it("cleanup is idempotent and does not throw on multiple calls", async () => {
    const schema = { type: "object", properties: {} };
    const result = await createOutputSchemaFile(schema);

    await result.cleanup();
    // Call cleanup again - should not throw
    await expect(result.cleanup()).resolves.toBeUndefined();
    // And again
    await expect(result.cleanup()).resolves.toBeUndefined();
  });

  it("throws error when schema is not a plain object (null)", async () => {
    await expect(createOutputSchemaFile(null)).rejects.toThrow(
      "outputSchema must be a plain JSON object",
    );
  });

  it("throws error when schema is not a plain object (array)", async () => {
    await expect(createOutputSchemaFile([1, 2, 3])).rejects.toThrow(
      "outputSchema must be a plain JSON object",
    );
  });

  it("throws error when schema is not a plain object (string)", async () => {
    await expect(createOutputSchemaFile("invalid")).rejects.toThrow(
      "outputSchema must be a plain JSON object",
    );
  });

  it("throws error when schema is not a plain object (number)", async () => {
    await expect(createOutputSchemaFile(123)).rejects.toThrow(
      "outputSchema must be a plain JSON object",
    );
  });

  it("throws error when schema is not a plain object (boolean)", async () => {
    await expect(createOutputSchemaFile(true)).rejects.toThrow(
      "outputSchema must be a plain JSON object",
    );
  });

  it("handles nested objects in schema", async () => {
    const schema = {
      type: "object",
      properties: {
        address: {
          type: "object",
          properties: {
            street: { type: "string" },
            city: { type: "string" },
            zip: { type: "string" },
          },
        },
      },
    };

    const result = await createOutputSchemaFile(schema);

    try {
      const fileContent = fs.readFileSync(result.schemaPath!, "utf8");
      const parsedContent = JSON.parse(fileContent);
      expect(parsedContent).toEqual(schema);
    } finally {
      await result.cleanup();
    }
  });

  it("handles schema with arrays", async () => {
    const schema = {
      type: "object",
      properties: {
        tags: {
          type: "array",
          items: { type: "string" },
        },
      },
    };

    const result = await createOutputSchemaFile(schema);

    try {
      const fileContent = fs.readFileSync(result.schemaPath!, "utf8");
      const parsedContent = JSON.parse(fileContent);
      expect(parsedContent).toEqual(schema);
    } finally {
      await result.cleanup();
    }
  });

  it("handles empty object schema", async () => {
    const schema = {};
    const result = await createOutputSchemaFile(schema);

    try {
      const fileContent = fs.readFileSync(result.schemaPath!, "utf8");
      const parsedContent = JSON.parse(fileContent);
      expect(parsedContent).toEqual(schema);
    } finally {
      await result.cleanup();
    }
  });

  it("handles complex schema with all JSON types", async () => {
    const schema = {
      type: "object",
      properties: {
        stringProp: { type: "string" },
        numberProp: { type: "number" },
        booleanProp: { type: "boolean" },
        nullProp: { type: "null" },
        arrayProp: { type: "array", items: { type: "string" } },
        objectProp: {
          type: "object",
          properties: {
            nested: { type: "string" },
          },
        },
      },
      required: ["stringProp", "numberProp"],
      additionalProperties: false,
    };

    const result = await createOutputSchemaFile(schema);

    try {
      const fileContent = fs.readFileSync(result.schemaPath!, "utf8");
      const parsedContent = JSON.parse(fileContent);
      expect(parsedContent).toEqual(schema);
    } finally {
      await result.cleanup();
    }
  });
});
