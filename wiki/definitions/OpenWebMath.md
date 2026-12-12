---
type: definition
kind: object
family: dataset
summary: "An open corpus of 14.7B tokens of English mathematical web text from Common Crawl, with the LaTeX of its equations kept."
axis: data
source: "[[paster2023openwebmath]]"
locator: "Section 3.1; Section 1"
modality: text
task: "Language-model pretraining or finetuning: each instance is an unlabelled text document, and the datasheet records no label."
examples: 6.3e6
input-size: "One web page of plain text with its LaTeX equations kept as text, of no fixed length; 14.7B tokens in all, counted with the LLaMA tokenizer."
synthetic: no
review: draft
---

**OpenWebMath** is an open corpus of 14.7 billion tokens of English mathematical web text, extracted from Common Crawl and released on the Hugging Face Hub ([[paster2023openwebmath]]). Its 6.3 million documents are the text of web pages that contain mathematics — questions and answers from forums, educational and reference pages, blog posts and papers — with the mathematical content kept in the form of LaTeX equations rather than lost with the page's markup. The pipeline has five stages: a prefilter that keeps pages carrying a LaTeX marker, a popular LaTeX symbol, or a high score from a classifier of mathematical content; a text extraction built on Resiliparse that recovers equations from MathJax delimiters, MathML blocks and other encodings; filters that remove documents that are not English, that score low on the classifier of mathematical content, or whose perplexity under a language model trained on ProofPile is above 15,000; near-duplicate removal by SimHash at a threshold of 0.7; and manual inspection of the largest domains. The corpus is English-only and holds the text of the mathematics, not the figures that accompany it.

```quote
For the purposes of this work, we define a mathematical document as a document containing either core mathematical contents such as theorems, definitions, proofs, questions and answers, formal mathematics, or interdisciplinary documents featuring mathematical formulas within fields like physics, chemistry, biology, economics, and finance. [...] We publically release OpenWebMath, a dataset of 14.7B tokens of high-quality mathematical web text.
```

## Remarks

- The corpus is released under the ODC-By 1.0 licence, and its users are asked to abide by the Common Crawl terms of use (Appendix E). The family `dataset` has no licence property, so the licence is recorded here and not in the front matter.
- `examples` counts documents, which the datasheet puts at 6.3 million (Appendix E), not tokens. The 14.7B tokens are counted with the LLaMA tokenizer (Section 4; Appendix D).
- The paper ran its pipeline once over Common Crawl and reports no ablation of its thresholds, which were fixed by manual inspection of examples (Appendix A).
- The released corpus is at https://huggingface.co/datasets/open-web-math/open-web-math (Section 1).
