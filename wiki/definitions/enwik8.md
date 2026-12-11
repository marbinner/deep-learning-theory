---
type: definition
kind: object
family: dataset
summary: "The first 100 million bytes of the complete English Wikipedia data of 3 March 2006, the file of the Hutter Prize compression contest."
aliases: ["Hutter Prize dataset"]
axis: data
source: "[[graves2013generating]]"
locator: "Section 3.2"
modality: [text]
task: "The next byte of the text, predicted one byte at a time and scored in bits per byte; the same file is compressed to as small a file as possible in the Hutter Prize, the compressed file also containing the code of the compressor, so that its size is a measure of the minimum description length (Section 3.2)."
examples: 100000000
synthetic: no
review: draft
---

**enwik8** is the first 100 million bytes of the complete English Wikipedia data as it was on 3 March 2006. It is the file of the Hutter Prize, a compression challenge that Marcus Hutter, Jim Bowery and Matt Mahoney organised in 2006 ([[graves2013generating]], Section 3.2). In character-level language modelling it is described as 100M bytes of unprocessed Wikipedia text, including markup and non-Latin characters, with 205 unique bytes ([[alrfou2019character]], Section 3). It is used as a benchmark both of compression, where the 100 million bytes are compressed to as small a file as possible and the compressed file must also include the code of the compressor, so that its size is a measure of the minimum description length, and of language modelling, which predicts one byte at a time (Section 3.2).

```quote
In 2006 Marcus Hutter, Jim Bowery and Matt Mahoney organised the following challenge, commonly known as Hutter prize [17]: to compress the first 100 million bytes of the complete English Wikipedia data (as it was at a certain time on March 3rd 2006) to as small a file as possible. The file had to include not only the compressed data, but also the code implementing the compression algorithm. Its size can therefore be considered a measure of the minimum description length [13] of the data using a two part coding scheme.
```

## Remarks

- The data contains XML tags used to define metadata, website addresses and markup that indicates page formatting, as well as foreign words and article text, which makes it unlike text corpora collected for language modelling (Section 3.2).
- In the paper's experiments the first 96M bytes are split into sequences of 100 bytes for training and the remaining 4M are used for validation; the data contains 205 one-byte Unicode symbols, and the network predicts one byte at a time (Section 3.2).
- The 100,000,000 examples are the bytes of the file, each of which the network predicts one at a time, not documents (Section 3.2).
