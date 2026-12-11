---
type: paper
title: "Gemma: Open Models Based on Gemini Research and Technology"
authors: [Gemma Team, Thomas Mesnard, Cassidy Hardin, Robert Dadashi, Surya Bhupatiraju, Shreya Pathak, Laurent Sifre, Morgane Rivière, Mihir Sanjay Kale, Juliette Love, Pouya Tafti, Léonard Hussenot, Pier Giuseppe Sessa, Aakanksha Chowdhery, Adam Roberts, Aditya Barua, Alex Botev, Alex Castro-Ros, Ambrose Slone, Amélie Héliou, Andrea Tacchetti, Anna Bulanova, Antonia Paterson, Beth Tsai, Bobak Shahriari, Charline Le Lan, Christopher A. Choquette-Choo, Clément Crepy, Daniel Cer, Daphne Ippolito, David Reid, Elena Buchatskaya, Eric Ni, Eric Noland, Geng Yan, George Tucker, George-Christian Muraru, Grigory Rozhdestvenskiy, Henryk Michalewski, Ian Tenney, Ivan Grishchenko, Jacob Austin, James Keeling, Jane Labanowski, Jean-Baptiste Lespiau, Jeff Stanway, Jenny Brennan, Jeremy Chen, Johan Ferret, Justin Chiu, Justin Mao-Jones, Katherine Lee, Kathy Yu, Katie Millican, Lars Lowe Sjoesund, Lisa Lee, Lucas Dixon, Machel Reid, Maciej Mikuła, Mateo Wirth, Michael Sharman, Nikolai Chinaev, Nithum Thain, Olivier Bachem, Oscar Chang, Oscar Wahltinez, Paige Bailey, Paul Michel, Petko Yotov, Rahma Chaabouni, Ramona Comanescu, Reena Jana, Rohan Anil, Ross McIlroy, Ruibo Liu, Ryan Mullins, Samuel L. Smith, Sebastian Borgeaud, Sertan Girgin, Sholto Douglas, Shree Pandya, Siamak Shakeri, Soham De, Ted Klimenko, Tom Hennigan, Vlad Feinberg, Wojciech Stokowiec, Yu-hui Chen, Zafarali Ahmed, Zhitao Gong, Tris Warkentin, Ludovic Peran, Minh Giang, Clément Farabet, Oriol Vinyals, Jeff Dean, Koray Kavukcuoglu, Demis Hassabis, Zoubin Ghahramani, Douglas Eck, Joelle Barral, Fernando Pereira, Eli Collins, Armand Joulin, Noah Fiedel, Evan Senter, Alek Andreev, Kathleen Kenealy]
year: 2024
venue: "arXiv preprint"
arxiv: "2403.08295"
summary: Introduces the Gemma family of 2B and 7B open language models, their architecture, training data, instruction tuning and evaluation.
review: draft
---

## What it shows

- The Gemma models are decoder-only transformers of 2 billion and 7 billion parameters, trained on a context length of 8192 tokens, released as pretrained and instruction-tuned checkpoints with open weights.
- The 7B model has 28 layers, a width of 3072, a feed-forward hidden dimension of 49152, 16 query heads, 16 key and value heads and a head size of 256; the 2B model has 18 layers, a width of 2048, 8 query heads and one key and value head, so it uses multi-query attention while the 7B model uses multi-head attention.
- Both sizes use rotary positional embeddings in each layer, shared input and output embeddings, an approximation of the GeGLU activation in place of the ReLU, and RMSNorm on the input of each attention and feed-forward sub-layer.
- The vocabulary has 256k entries, inherited from Gemini, and the parameter counts are 786,825,216 embedding and 7,751,248,896 non-embedding parameters for the 7B model.
- Gemma 7B is pretrained on 6T tokens of primarily English web documents, mathematics and code; the 2B model on 3T. The models are not multimodal.
- The instruction-tuned checkpoints are trained by supervised fine-tuning on English synthetic and human-written prompt-response pairs, followed by reinforcement learning from human feedback with a reward model trained on labelled preference data.

## Limits

- The report does not give the optimizer, the learning-rate schedule, the batch size or the numerical precision of pretraining; it says only that the optimizer state is sharded with techniques similar to ZeRO-3.
- The report gives the feed-forward hidden dimension as 49152 for the 7B model and the vocabulary as 256128, while the configuration file of the released weights gives `intermediate_size` 24576 and `vocab_size` 256000.
- The report gives no release date and no licence: the [[google2024modelcard|model card]] of the released weights gives the licence, and [[banks2024gemma|Google's announcement]] of 21 February 2024 gives the release date.
- The evaluation is on academic benchmarks and human preference studies; the report contains no theorem about the models.
