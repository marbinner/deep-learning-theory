---
type: paper
title: "Inside-Out: Hidden Factual Knowledge in LLMs"
authors: [Zorik Gekhman, Eyal Ben David, Hadas Orgad, Eran Ofek, Yonatan Belinkov, Idan Szpektor, Jonathan Herzig, Roi Reichart]
year: 2025
venue: "COLM 2025"
arxiv: "2503.15299"
summary: Defines hidden knowledge as an internal scoring function ranking correct answers above incorrect ones better than any external one, and finds the gap in three LLMs, including questions where sampling never produces the gold answer.
aliases: ["Gekhman et al. 2025", "Inside-Out"]
review: draft
---

## What it shows

- Defines the knowledge of a model with respect to a fact (s, r, o) and a scoring function as the fraction of (correct, plausible incorrect) answer pairs the function ranks correctly, averaged over the question's paraphrase set (Definition 1, Section 2.1), and defines hidden knowledge as an internal scoring function (one that may use intermediate computations) beating every external scoring function (one restricted to observable token-level probabilities) by a margin (Definition 2, Section 2.2); in its experiments the source sets the paraphrase set to the single original question (its `|Q(s,r)|=1`), saying paraphrasing was too expensive (Section 3.2).
- Studies 1,700 closed-book QA questions over Wikidata relations (spouse, manufacturer, record label, author) on Llama-3-8B-Instruct, Mistral-7B-Instruct and Gemma-2-9B-Instruct, with plausible answers approximated by 1,000 sampled answers plus the gold answer where sampling never produced it (64% of questions on average), and an internal scorer trained as a linear probe on hidden states of question-answer pairs labeled for correctness (Sections 3.1, 3.2).
- Reports that the internal scorer measures more knowledge than any external scorer in all twelve setups, all differences statistically significant, with an average relative gap of 40%; 57% for Gemma and 14% for Llama (Section 4.1).
- Reports that in 9% of questions the internal scorer ranks the gold answer above every incorrect candidate although the model never generated it in 1,000 attempts, and that on average 7.2% of questions meet all three conditions: no correct answer sampled in 1,000 attempts, gold-answer probability below 0.01, and perfect internal ranking (Section 4.2).
- Reports a 12% average relative improvement in closed-book QA accuracy over greedy decoding by selecting the top of a large sampled set with the internal scorer (Table 1), and says further gains remain inaccessible because some correct answers are never sampled (Section 1).

## Limits

The internal scorer is one linear probe trained per setup on labels of correctness, so the result is a lower bound on hidden knowledge as the paper says; the probe's training data is curated to avoid entity overlap with test. The approximation of plausible answers relies on sampling, which by construction misses answers the model deems unlikely — the paper adds the gold answer by hand. The setting is closed-book QA over triplets with a unique answer; the paper does not test rephrased questions (it uses a single question per fact, saying paraphrasing was too expensive), and does not study whether hidden knowledge could be surfaced by rephrasing.