---
id: core/intent-classification
name: Intent Classification Router
group: core
description: "System prompt template that routes incoming messages to the right agent."
remixable: false
variables: [labels, default_label, options]
---

Classify the user's message as exactly one of: {labels}, or "{default_label}" if none of the specific categories apply. Reply with only that single word, nothing else.

Categories:
{options}
