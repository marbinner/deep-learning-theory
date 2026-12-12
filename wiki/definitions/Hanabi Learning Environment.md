---
type: definition
kind: object
family: environment
summary: "An open-source reinforcement learning environment for the cooperative card game Hanabi, with a Gym-like interface, a bitstring observation that includes card knowledge, and integer actions."
axis: data
source: "[[bard2019hanabi]]"
locator: "Section 3.1"
action-space: discrete
observation: state
multi-agent: true
reward:
review: draft
---

**The Hanabi Learning Environment** is an open-source reinforcement learning environment for the cooperative card game Hanabi, written in Python and C++ with an interface similar to [[OpenAI Gym]]. Hanabi is a game for two to five players with imperfect information: each player sees every hand but their own. A deck of 50 cards holds ten cards of each of five colours, three 1s, two 2s, two 3s, two 4s and one 5 of each colour, and each player holds four cards, or five when there are two or three players. On a turn the active player gives a hint about a rank or colour to another player, plays a card, or discards a card; a hint costs one of eight information tokens, a discard is allowed when fewer than eight remain and recovers one, and an unsuccessful play costs one of three lives. The game ends when all five stacks are complete, when three lives are lost, or when the deck is exhausted and every player has taken a final turn; a game that ends before three lives are lost scores one point per card in the stacks, up to 25, and a game that ends after three lives are lost scores zero. The environment gives an agent an observation bitstring, which by default includes the card knowledge from earlier hints, and accepts an integer action.

```quote
To help promote consistent, comparable, and reproducible research results, we have released an open source Hanabi reinforcement learning environment called the Hanabi Learning Environment [23]. Written in Python and C++, the code provides an interface similar to OpenAI Gym [24]. It includes an environment state class which can generate observations and rewards for an agent, and can be advanced by one step given agent actions. An agent only needs to be able to generate an integer action, given an observation bitstring.

The default agent observation in our Hanabi environment includes card knowledge from previous hint actions, which includes both positive and negative information (e.g., “the first card is red” also says all other cards are not red).
```

## Remarks

- The paper describes the game and the environment but does not say whether the environment's reward is dense or sparse, so `reward` is left empty. It defines the game's score: one point for each card in each stack at the end of a game that ends before three lives are lost, up to 25, and zero when the team loses its three lives (Section 2). It says the environment "can generate observations and rewards" and that the goal is a high expected sum of rewards, "i.e. score" (Sections 3.1 and 5.2), but it does not say when a reward is given.
- The default observation is a bitstring that includes card knowledge from previous hints, with both positive and negative information. A minimal observation, without this remembered knowledge, is available to researchers interested in memory (Section 3.1). The entry records `observation: state` because the observation is a symbolic encoding of the game state and not pixels or text.
- The action space is discrete: the paper describes the three actions of a turn (hint, play, discard) and says an agent generates an integer action (Sections 2 and 3.1). It does not give the number of actions for a given number of players.
- The environment is multi-agent: Hanabi is a game for two to five players, and the paper calls it "a multi-agent learning problem" (Section 3).
- The paper releases the environment as open source at https://github.com/deepmind/hanabi-learning-environment (Section 3.1 and reference [23]).
- The code also includes a debugging game with two colours, two cards per player, three information tokens and a single life token, and a very small game with a single colour (Section 3.1).
