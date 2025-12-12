/**
 * Program IDL in camelCase format in order to be used in JS/TS.
 *
 * Note that this is only a type helper and is not the actual IDL. The original
 * IDL can be found at `target/idl/risky_one_program.json`.
 */
export type RiskyOneProgram = {
  "address": "33hVzxEiiWXn43ES3tWSE4kfjLJ6BtmFNU5ZCNtNjeaw",
  "metadata": {
    "name": "riskyOneProgram",
    "version": "0.1.0",
    "spec": "0.1.0",
    "description": "Created with Anchor"
  },
  "instructions": [
    {
      "name": "claimPrincipal",
      "discriminator": [
        126,
        115,
        235,
        153,
        162,
        140,
        69,
        171
      ],
      "accounts": [
        {
          "name": "user",
          "writable": true,
          "signer": true
        },
        {
          "name": "riskyOneGoal",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  114,
                  105,
                  115,
                  107,
                  121,
                  95,
                  103,
                  111,
                  97,
                  108
                ]
              },
              {
                "kind": "account",
                "path": "user"
              },
              {
                "kind": "account",
                "path": "risky_one_goal.stake_mint",
                "account": "goalAccountHighRisk"
              }
            ]
          }
        },
        {
          "name": "userKey",
          "relations": [
            "riskyOneGoal"
          ]
        },
        {
          "name": "pdaAta",
          "writable": true
        },
        {
          "name": "userAta",
          "writable": true
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        }
      ],
      "args": []
    },
    {
      "name": "createGoalHighRisk",
      "discriminator": [
        174,
        9,
        183,
        243,
        241,
        160,
        47,
        80
      ],
      "accounts": [
        {
          "name": "user",
          "writable": true,
          "signer": true
        },
        {
          "name": "userAta",
          "writable": true
        },
        {
          "name": "stakeMint"
        },
        {
          "name": "riskyOneGoal",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  114,
                  105,
                  115,
                  107,
                  121,
                  95,
                  103,
                  111,
                  97,
                  108
                ]
              },
              {
                "kind": "account",
                "path": "user"
              },
              {
                "kind": "account",
                "path": "stakeMint"
              }
            ]
          }
        },
        {
          "name": "pdaAta",
          "writable": true
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        },
        {
          "name": "rent",
          "address": "SysvarRent111111111111111111111111111111111"
        },
        {
          "name": "associatedTokenProgram",
          "address": "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"
        }
      ],
      "args": [
        {
          "name": "stakeAmount",
          "type": "u64"
        },
        {
          "name": "goalEndTimestamp",
          "type": "i64"
        }
      ]
    },
    {
      "name": "resolveGoalHighRisk",
      "discriminator": [
        150,
        233,
        252,
        252,
        216,
        132,
        98,
        143
      ],
      "accounts": [
        {
          "name": "verifier",
          "signer": true
        },
        {
          "name": "riskyOneGoal",
          "writable": true
        },
        {
          "name": "pdaAta",
          "writable": true
        },
        {
          "name": "failurePoolAta",
          "writable": true
        },
        {
          "name": "userKey",
          "relations": [
            "riskyOneGoal"
          ]
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        },
        {
          "name": "clock",
          "address": "SysvarC1ock11111111111111111111111111111111"
        }
      ],
      "args": [
        {
          "name": "isSuccess",
          "type": "bool"
        }
      ]
    }
  ],
  "accounts": [
    {
      "name": "goalAccountHighRisk",
      "discriminator": [
        121,
        150,
        59,
        211,
        39,
        149,
        5,
        227
      ]
    }
  ],
  "errors": [
    {
      "code": 6000,
      "name": "goalNotExpired",
      "msg": "Goal deadline has not yet been reached."
    },
    {
      "code": 6001,
      "name": "goalAlreadyResolved",
      "msg": "Goal has already been resolved."
    },
    {
      "code": 6002,
      "name": "goalFailedForfeit",
      "msg": "Goal failed. Principal is forfeited and cannot be claimed."
    },
    {
      "code": 6003,
      "name": "principalAlreadyClaimed",
      "msg": "Principal has already been claimed for this goal."
    }
  ],
  "types": [
    {
      "name": "goalAccountHighRisk",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "userKey",
            "type": "pubkey"
          },
          {
            "name": "stakeMint",
            "type": "pubkey"
          },
          {
            "name": "stakedAmount",
            "type": "u64"
          },
          {
            "name": "goalEndTimestamp",
            "type": "i64"
          },
          {
            "name": "isSuccessful",
            "type": "bool"
          },
          {
            "name": "claimed",
            "type": "bool"
          },
          {
            "name": "bump",
            "type": "u8"
          }
        ]
      }
    }
  ]
};
