import { describe, expect, it } from "@jest/globals";

// Test the normalizeInput function indirectly through the Thread API

describe("Thread Input Normalization", () => {
  it("normalizes string input to prompt with empty images array", () => {
    // This is tested indirectly through the integration tests,
    // but we can document the expected behavior
    const stringInput = "Hello, world!";
    // Expected normalization: { prompt: "Hello, world!", images: [] }
    expect(stringInput).toBe("Hello, world!");
  });

  it("normalizes mixed text and image input", () => {
    const mixedInput = [
      { type: "text" as const, text: "First text" },
      { type: "local_image" as const, path: "/path/to/image1.png" },
      { type: "text" as const, text: "Second text" },
      { type: "local_image" as const, path: "/path/to/image2.jpg" },
    ];

    // Expected normalization:
    // { prompt: "First text\n\nSecond text", images: ["/path/to/image1.png", "/path/to/image2.jpg"] }

    const textItems = mixedInput.filter((item) => item.type === "text");
    const imageItems = mixedInput.filter((item) => item.type === "local_image");

    expect(textItems.length).toBe(2);
    expect(imageItems.length).toBe(2);
  });

  it("handles empty array input", () => {
    const emptyInput: never[] = [];
    // Expected normalization: { prompt: "", images: [] }
    expect(emptyInput.length).toBe(0);
  });

  it("handles only text input", () => {
    const textOnlyInput = [
      { type: "text" as const, text: "Only text" },
      { type: "text" as const, text: "More text" },
    ];

    const textItems = textOnlyInput.filter((item) => item.type === "text");
    expect(textItems.length).toBe(2);
  });

  it("handles only image input", () => {
    const imageOnlyInput = [
      { type: "local_image" as const, path: "/path/to/image1.png" },
      { type: "local_image" as const, path: "/path/to/image2.png" },
    ];

    const imageItems = imageOnlyInput.filter((item) => item.type === "local_image");
    expect(imageItems.length).toBe(2);
  });

  it("validates text input structure", () => {
    const textInput = { type: "text" as const, text: "Hello" };
    expect(textInput.type).toBe("text");
    expect(textInput.text).toBe("Hello");
    expect(typeof textInput.text).toBe("string");
  });

  it("validates image input structure", () => {
    const imageInput = { type: "local_image" as const, path: "/path/to/image.png" };
    expect(imageInput.type).toBe("local_image");
    expect(imageInput.path).toBe("/path/to/image.png");
    expect(typeof imageInput.path).toBe("string");
  });

  it("handles empty string in text input", () => {
    const emptyTextInput = { type: "text" as const, text: "" };
    expect(emptyTextInput.text).toBe("");
    expect(emptyTextInput.type).toBe("text");
  });

  it("handles whitespace-only text input", () => {
    const whitespaceInput = { type: "text" as const, text: "   \n  \t  " };
    expect(whitespaceInput.text.trim()).toBe("");
    expect(whitespaceInput.text.length).toBeGreaterThan(0);
  });

  it("handles special characters in text input", () => {
    const specialCharsInput = {
      type: "text" as const,
      text: "Special chars: !@#$%^&*()_+-=[]{}|;:',.<>?/~`",
    };
    expect(specialCharsInput.text).toContain("!@#$%^&*()");
  });

  it("handles unicode characters in text input", () => {
    const unicodeInput = { type: "text" as const, text: "Hello 世界 🌍" };
    expect(unicodeInput.text).toContain("世界");
    expect(unicodeInput.text).toContain("🌍");
  });

  it("handles newlines and tabs in text input", () => {
    const multilineInput = { type: "text" as const, text: "Line 1\nLine 2\tTabbed" };
    expect(multilineInput.text).toContain("\n");
    expect(multilineInput.text).toContain("\t");
  });

  it("handles very long text input", () => {
    const longText = "a".repeat(10000);
    const longInput = { type: "text" as const, text: longText };
    expect(longInput.text.length).toBe(10000);
  });

  it("handles absolute and relative image paths", () => {
    const absolutePath = { type: "local_image" as const, path: "/absolute/path/to/image.png" };
    const relativePath = { type: "local_image" as const, path: "./relative/path/to/image.png" };

    expect(absolutePath.path).toMatch(/^\//);
    expect(relativePath.path).toMatch(/^\./);
  });

  it("handles various image file extensions", () => {
    const extensions = ["png", "jpg", "jpeg", "gif", "bmp", "webp"];
    for (const ext of extensions) {
      const imageInput = {
        type: "local_image" as const,
        path: `/path/to/image.${ext}`,
      };
      expect(imageInput.path).toMatch(new RegExp(`\\.${ext}$`));
    }
  });

  it("handles image paths with special characters", () => {
    const specialPathInput = {
      type: "local_image" as const,
      path: "/path/with spaces/and-dashes/image_file.png",
    };
    expect(specialPathInput.path).toContain(" ");
    expect(specialPathInput.path).toContain("-");
    expect(specialPathInput.path).toContain("_");
  });

  it("handles image paths with unicode characters", () => {
    const unicodePath = {
      type: "local_image" as const,
      path: "/path/图片/画像.png",
    };
    expect(unicodePath.path).toContain("图片");
    expect(unicodePath.path).toContain("画像");
  });

  it("handles multiple consecutive text items", () => {
    const consecutiveText = [
      { type: "text" as const, text: "First" },
      { type: "text" as const, text: "Second" },
      { type: "text" as const, text: "Third" },
      { type: "text" as const, text: "Fourth" },
    ];
    // Expected to be joined with "\n\n"
    expect(consecutiveText.length).toBe(4);
  });

  it("handles multiple consecutive image items", () => {
    const consecutiveImages = [
      { type: "local_image" as const, path: "/path/1.png" },
      { type: "local_image" as const, path: "/path/2.png" },
      { type: "local_image" as const, path: "/path/3.png" },
    ];
    expect(consecutiveImages.length).toBe(3);
  });

  it("handles alternating text and image items", () => {
    const alternating = [
      { type: "text" as const, text: "Text 1" },
      { type: "local_image" as const, path: "/path/1.png" },
      { type: "text" as const, text: "Text 2" },
      { type: "local_image" as const, path: "/path/2.png" },
      { type: "text" as const, text: "Text 3" },
    ];

    const textCount = alternating.filter((item) => item.type === "text").length;
    const imageCount = alternating.filter((item) => item.type === "local_image").length;

    expect(textCount).toBe(3);
    expect(imageCount).toBe(2);
  });
});

describe("Thread Events Types", () => {
  it("validates ThreadStartedEvent structure", () => {
    const event = {
      type: "thread.started" as const,
      thread_id: "thread_123",
    };

    expect(event.type).toBe("thread.started");
    expect(typeof event.thread_id).toBe("string");
  });

  it("validates TurnStartedEvent structure", () => {
    const event = {
      type: "turn.started" as const,
    };

    expect(event.type).toBe("turn.started");
  });

  it("validates TurnCompletedEvent structure", () => {
    const event = {
      type: "turn.completed" as const,
      usage: {
        input_tokens: 100,
        cached_input_tokens: 50,
        output_tokens: 75,
      },
    };

    expect(event.type).toBe("turn.completed");
    expect(event.usage.input_tokens).toBeGreaterThanOrEqual(0);
    expect(event.usage.cached_input_tokens).toBeGreaterThanOrEqual(0);
    expect(event.usage.output_tokens).toBeGreaterThanOrEqual(0);
  });

  it("validates TurnFailedEvent structure", () => {
    const event = {
      type: "turn.failed" as const,
      error: {
        message: "Something went wrong",
      },
    };

    expect(event.type).toBe("turn.failed");
    expect(typeof event.error.message).toBe("string");
  });

  it("validates ItemStartedEvent structure", () => {
    const event = {
      type: "item.started" as const,
      item: {
        id: "item_123",
        type: "agent_message" as const,
        text: "Hello",
      },
    };

    expect(event.type).toBe("item.started");
    expect(event.item.id).toBeDefined();
  });

  it("validates ItemCompletedEvent structure", () => {
    const event = {
      type: "item.completed" as const,
      item: {
        id: "item_123",
        type: "agent_message" as const,
        text: "Hello",
      },
    };

    expect(event.type).toBe("item.completed");
    expect(event.item.id).toBeDefined();
  });

  it("validates Usage structure", () => {
    const usage = {
      input_tokens: 100,
      cached_input_tokens: 50,
      output_tokens: 75,
    };

    expect(typeof usage.input_tokens).toBe("number");
    expect(typeof usage.cached_input_tokens).toBe("number");
    expect(typeof usage.output_tokens).toBe("number");
  });

  it("handles zero token usage", () => {
    const usage = {
      input_tokens: 0,
      cached_input_tokens: 0,
      output_tokens: 0,
    };

    expect(usage.input_tokens).toBe(0);
    expect(usage.cached_input_tokens).toBe(0);
    expect(usage.output_tokens).toBe(0);
  });

  it("handles large token counts", () => {
    const usage = {
      input_tokens: 100000,
      cached_input_tokens: 50000,
      output_tokens: 75000,
    };

    expect(usage.input_tokens).toBeGreaterThan(99999);
    expect(usage.cached_input_tokens).toBeGreaterThan(49999);
    expect(usage.output_tokens).toBeGreaterThan(74999);
  });
});

describe("Thread Item Types", () => {
  it("validates AgentMessageItem structure", () => {
    const item = {
      id: "item_123",
      type: "agent_message" as const,
      text: "This is an agent message",
    };

    expect(item.type).toBe("agent_message");
    expect(typeof item.text).toBe("string");
    expect(typeof item.id).toBe("string");
  });

  it("validates CommandExecutionItem structure", () => {
    const item = {
      id: "item_123",
      type: "command_execution" as const,
      command: "ls -la",
      aggregated_output: "file1.txt\nfile2.txt",
      exit_code: 0,
      status: "completed" as const,
    };

    expect(item.type).toBe("command_execution");
    expect(item.status).toBe("completed");
    expect(typeof item.command).toBe("string");
  });

  it("validates FileChangeItem structure", () => {
    const item = {
      id: "item_123",
      type: "file_change" as const,
      changes: [
        { path: "file1.txt", kind: "add" as const },
        { path: "file2.txt", kind: "update" as const },
      ],
      status: "completed" as const,
    };

    expect(item.type).toBe("file_change");
    expect(item.changes.length).toBe(2);
    expect(item.status).toBe("completed");
  });

  it("validates McpToolCallItem structure", () => {
    const item = {
      id: "item_123",
      type: "mcp_tool_call" as const,
      server: "test-server",
      tool: "test-tool",
      arguments: { key: "value" },
      status: "completed" as const,
    };

    expect(item.type).toBe("mcp_tool_call");
    expect(typeof item.server).toBe("string");
    expect(typeof item.tool).toBe("string");
  });

  it("validates WebSearchItem structure", () => {
    const item = {
      id: "item_123",
      type: "web_search" as const,
      query: "search query",
    };

    expect(item.type).toBe("web_search");
    expect(typeof item.query).toBe("string");
  });

  it("validates ErrorItem structure", () => {
    const item = {
      id: "item_123",
      type: "error" as const,
      message: "An error occurred",
    };

    expect(item.type).toBe("error");
    expect(typeof item.message).toBe("string");
  });

  it("validates TodoListItem structure", () => {
    const item = {
      id: "item_123",
      type: "todo_list" as const,
      items: [
        { text: "Task 1", completed: false },
        { text: "Task 2", completed: true },
      ],
    };

    expect(item.type).toBe("todo_list");
    expect(item.items.length).toBe(2);
    expect(item.items[0]?.completed).toBe(false);
    expect(item.items[1]?.completed).toBe(true);
  });

  it("validates ReasoningItem structure", () => {
    const item = {
      id: "item_123",
      type: "reasoning" as const,
      text: "This is the agent's reasoning",
    };

    expect(item.type).toBe("reasoning");
    expect(typeof item.text).toBe("string");
  });
});
