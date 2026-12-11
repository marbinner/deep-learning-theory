---
type: paper
title: "Generating Sequences With Recurrent Neural Networks"
authors:
  - "Alex Graves"
year: 2013
venue: "arXiv preprint"
arxiv: "1308.0850"
summary: Shows how a deep LSTM recurrent network that predicts one data point at a time can generate text and handwriting, and reports byte-level language modelling on the Hutter Prize Wikipedia data.
review: draft
---

## What it shows

- Defines the data of the Hutter Prize as the first 100 million bytes of the complete English Wikipedia data of 3 March 2006, the file compressed to as small a file as possible in the contest, with the compressor's code included in the file and its size a measure of the minimum description length (Section 3.2).
- Describes the data as Wikipedia text that also contains XML tags, website addresses and markup, and reports that it has 205 one-byte Unicode symbols (Section 3.2).
- Trains a character-level LSTM with seven hidden layers of 700 cells, about 21.3M weights, on the first 96M bytes split into sequences of 100 bytes, and validates on the remaining 4M (Section 3.2).
- Reports bits-per-character of 1.42 on the training data, 1.67 on the validation data with fixed weights and 1.33 with dynamic evaluation (Table 2).

## Limits

- The paper uses the Hutter Prize data and does not introduce it: it attributes the contest to Marcus Hutter, Jim Bowery and Matt Mahoney in 2006 (Section 3.2).
- It gives no test split of the data: it trains on the first 96M bytes and validates on the remaining 4M (Section 3.2).
- It reports the bits-per-character of one network and, for context, the Hutter Prize winner's 1.28 and zip's more than 2, not a systematic comparison of compressors (Section 3.2).
