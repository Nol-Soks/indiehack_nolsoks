/**
 * Program IDL in camelCase format in order to be used in JS/TS.
 *
 * Note that this is only a type helper and is not the actual IDL. The original
 * IDL can be found at `target/idl/risk_free_program.json`.
 */
export type RiskFreeProgram = {
  "address": "9hNSJtpbfawuUNR6F13zy3yJZuFJzvwccPZw24uu7YTi",
  "metadata": {
    "name": "riskFreeProgram",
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
          "name": "riskFreeGoal",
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
                  95,
                  102,
                  114,
                  101,
                  101,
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
                "path": "risk_free_goal.stake_mint",
                "account": "goalAccountRiskFree"
              }
            ]
          }
        },
        {
          "name": "userKey",
          "relations": [
            "riskFreeGoal"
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
      "name": "createGoalRiskFree",
      "discriminator": [
        79,
        204,
        230,
        234,
        204,
        82,
        71,
        150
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
          "name": "riskFreeGoal",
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
                  95,
                  102,
                  114,
                  101,
                  101,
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
      "name": "resolveGoalRiskFree",
      "discriminator": [
        150,
        120,
        21,
        177,
        222,
        149,
        68,
        157
      ],
      "accounts": [
        {
          "name": "verifier",
          "docs": [
            "CHECK;"
          ],
          "signer": true
        },
        {
          "name": "riskFreeGoal",
          "writable": true
        },
        {
          "name": "userKey",
          "relations": [
            "riskFreeGoal"
          ]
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
      "name": "goalAccountRiskFree",
      "discriminator": [
        222,
        13,
        9,
        112,
        93,
        20,
        90,
        207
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
      "name": "penaltyLockActive",
      "msg": "Penalty lock is still active. Cannot claim principal yet."
    }
  ],
  "types": [
    {
      "name": "goalAccountRiskFree",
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
            "name": "unlockTimestamp",
            "type": "i64"
          },
          {
            "name": "isSuccessful",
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
