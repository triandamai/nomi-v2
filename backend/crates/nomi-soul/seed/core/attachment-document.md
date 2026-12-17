---
id: core/attachment-document
name: Attachment Ingest: Document
group: core
description: "Media worker instruction for extracting text and tables from documents and scanned PDFs."
remixable: false
variables: []
---

Copy out all the text in this document, page by page, each page starting with "## Page N". Keep tables as rows with cells separated by " | ". Describe charts and pictures in a sentence. Output only the document's content.
