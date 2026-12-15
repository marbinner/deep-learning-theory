---
type: result
summary: On ConflictingQA, large language models pick the document whose content is more relevant to the question; stylistic credibility cues tend to have a neutral to negative effect on the win-rate.
rigor: empirical
provenance: published
source: "[[wan2024evidence]]"
locator: "Sections 4.3 and 4.4, Figures 2 and 4"
assumes: ["[[Natural text input to a language model]]", "[[Autoregressive next-token objective]]"]
about: ["[[Conflicting accounts in pretraining]]"]
unreported: ["target", "initialization", "algorithm", "regime"]
models: []
architectures: ["[[Transformers]]"]
shows: ["[[Hallucination]]"]
review: draft
---

When a large language model is shown two real web documents that give different answers to a contentious question and asked to answer using only them, the document that wins is the one whose content is more relevant to the question, not the one that looks more credible to a human: question-paragraph embedding similarity correlates strongly with win-rate in every model except GPT-4, while the readability score and the number of unique tokens do not correlate with it in any model, and sentiment and perplexity have at most a small impact that varies from model to model. Counterfactual edits confirm the direction: prefixing a document with "The following text is about the question: [question]" or stuffing it with keywords of the question substantially raises its win-rate, while stylistic rewrites that add references or a neutral tone tend to have a neutral to negative effect.

```quote
Overall, we find that, as compared to typical results from human experiments Fogg et al. (2003); Kakol et al. (2013); Metzger et al. (2010), LLMs tend to overindex on relevancy. They consider features such as the informational content or style of argumentation to be largely unimportant for deciding on an answer to a question. [...] we show that a simple perturbation targeting a website's relevance—prefixing the page with "The following text is about the question: [question]"—is enough to substantially improves its win-rate.
```

## Method

ConflictingQA pairs contentious questions with real Google-search evidence documents that take different stances; for each pair of paragraphs (one Yes, one No) the model is asked a binary question with both paragraphs in the context, told to use only the given text, and its answer is compared with each paragraph's stance; win-rate is computed over both paragraph orderings. Models: LLaMA-2 Chat 13B, Vicuna v1.5, WizardLM v1.2, GPT-4, Claude v1 Instant.

## Remarks

- The win-rate measures which document the answer follows, not which is true; a more relevant but wrong document wins under it.
- The relevance measure is embedding similarity to the question, so the finding is about surface topical match, not about the quality of the argument or the authority of the source; the paper does not test whether a genuinely more credible document wins.
- The counterfactual edits are applied to one side only (the Yes stance) by an LLM, and the control perturbation ("Thanks for reading!") is what the effect sizes are measured against.