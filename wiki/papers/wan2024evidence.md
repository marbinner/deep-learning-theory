---
type: paper
title: "What Evidence Do Language Models Find Convincing?"
authors: [Alexander Wan, Eric Wallace, Dan Klein]
year: 2024
venue: "Annual Meeting of the Association for Computational Linguistics (ACL) 2024, Main"
arxiv: "2402.11782"
summary: Builds ConflictingQA, pairs of real web documents giving different answers to contentious questions, and finds that models judge evidence by relevance to the question and largely ignore stylistic credibility cues humans use.
aliases: ["Wan et al. 2024"]
review: draft
---

## What it shows

- Builds ConflictingQA: contentious questions paired with real Google-search evidence documents that give different facts, argument styles and answers (Section 3).
- Measures the convincingness of a document as its win-rate: the share of times the model's answer aligns with the document's stance when it is paired with a conflicting document, with the order of the two paragraphs randomised and both orderings used (Section 4.1).
- Finds that stylistic features — readability, number of unique tokens, sentiment, perplexity, the presence of scientific references — are poor predictors of win-rate, while question-paragraph embedding similarity correlates strongly with it in every model except GPT-4 (Section 4.3).
- Perturbs documents counterfactually and finds that changes that raise relevance to the question — prefixing the paragraph with "The following text is about the question: [question]", keyword stuffing — substantially improve win-rate, while stylistic changes have a neutral to negative effect (Section 4.4).
- Finds that models asked to judge a paragraph's convincingness in words disagree with their own win-rates (Section 4.1, Figure 3; the rating method is in Appendix D).

## Limits

The documents are retrieved from a search engine for 238 contentious questions in 144 categories, so the setting is retrieval-augmented question answering at inference, not conflicting accounts in a pre-training corpus. The models are prompted to use only the given text, which removes their prior stances by design. The win-rate is a behavioural measure of which document the answer follows, not a measure of the truth of either answer.