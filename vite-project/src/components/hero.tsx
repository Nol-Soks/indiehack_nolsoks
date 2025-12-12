

import React, { useState, useEffect } from "react";
import { Connection, PublicKey, SystemProgram, SYSVAR_RENT_PUBKEY, Transaction } from "@solana/web3.js";
import { Program, AnchorProvider, BN } from "@project-serum/anchor";
import { 
    getAssociatedTokenAddress, 
    TOKEN_PROGRAM_ID, 
    createAssociatedTokenAccountInstruction, 
    createSyncNativeInstruction 
} from "@solana/spl-token";
import { useWallet } from "@solana/wallet-adapter-react";

// NOTE: Ensure this path is correct for your local setup!
import initialProgramIdl from '../../../contract1/target/idl/initial_program.json'; 

// --- CONFIGURATION CONSTANTS ---
// Replace these with your final deployed Program IDs
const initialProgramID = new PublicKey("8FYpMy5djxnmgd1rVpnJibZ1hEkZtoac5uWFGzQa13fL");
const riskFreeProgramID = new PublicKey("9hNSJtpbfawuUNR6F13zy3yJZuFJzvwccPZw24uu7YTi");
const riskyOneProgramID = new PublicKey("33hVzxEiiWXn43ES3tWSE4kfjLJ6BtmFNU5ZCNtNjeaw");
const ASSOCIATED_TOKEN_PROGRAM_ID = new PublicKey("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTqWBBQbZCs");
const stakeMint = new PublicKey("So11111111111111111111111111111111111111111"); 
const ALCHEMY_DEVNET_URL = "https://solana-devnet.g.alchemy.com/v2/-GeuHKpzTMY2A6N9p7Exgf117eYi9MTC";


const Hero = () => {
    // Hooks from the parent WalletProvider/ConnectionProvider
    const { publicKey, connected, sendTransaction } = useWallet();
    const [isGoalCreated, setIsGoalCreated] = useState(false);
    const [isLoading, setIsLoading] = useState(false); 

    // Create Anchor Provider instance using the connection defined in main.tsx
    const provider = new AnchorProvider(
        new Connection(ALCHEMY_DEVNET_URL, "confirmed"), 
        // @ts-ignore
        { publicKey, connected, sendTransaction }, // Use the wallet adapter context
        { preflightCommitment: "processed" }
    );

    useEffect(() => {
        if (publicKey) {
            console.log("Wallet connected:", publicKey.toBase58());
        }
    }, [publicKey]);

    const createGoal = async (riskTier: string, stakeAmount: number, goalDurationDays: number) => {
        if (!publicKey) {
            alert("Please connect your wallet first!");
            return;
        }
        setIsLoading(true);

        const userPublicKey = publicKey;
        const stakeAmountBN = new BN(stakeAmount); 
        const stakeAmountLamports = stakeAmount;
        const goalEndTimestamp = Math.floor(Date.now() / 1000) + goalDurationDays * 86400;

        try {
            // --- 1. WSOL PREPARATION: Create Temporary ATA & Wrap SOL ---
            const tempWsolAta = await getAssociatedTokenAddress(
                stakeMint, userPublicKey, false, TOKEN_PROGRAM_ID, ASSOCIATED_TOKEN_PROGRAM_ID
            );
            const prepInstructions = [];
            
            // 1a. Create the temporary WSOL ATA
            prepInstructions.push(
                createAssociatedTokenAccountInstruction(
                    userPublicKey, tempWsolAta, userPublicKey, stakeMint, TOKEN_PROGRAM_ID, ASSOCIATED_TOKEN_PROGRAM_ID
                )
            );
            // 1b. Transfer raw SOL into the new ATA (wrapping the SOL)
            prepInstructions.push(
                SystemProgram.transfer({
                    fromPubkey: userPublicKey, toPubkey: tempWsolAta, lamports: stakeAmountLamports, 
                })
            );
            // 1c. Sync the wrapped balance
            prepInstructions.push(
                createSyncNativeInstruction(tempWsolAta)
            );

            // --- 2. PDA DERIVATION ---
            const [riskFreeGoalPDA] = PublicKey.findProgramAddressSync(
                [Buffer.from("risk_free_goal"), userPublicKey.toBuffer(), stakeMint.toBuffer()], riskFreeProgramID
            );
            const riskFreePdaAta = await getAssociatedTokenAddress(
                stakeMint, riskFreeGoalPDA, true, TOKEN_PROGRAM_ID, ASSOCIATED_TOKEN_PROGRAM_ID
            );
            const [riskyOneGoalPDA] = PublicKey.findProgramAddressSync(
                [Buffer.from("risky_goal"), userPublicKey.toBuffer(), stakeMint.toBuffer()], riskyOneProgramID
            );
            const riskyOnePdaAta = await getAssociatedTokenAddress(
                stakeMint, riskyOneGoalPDA, true, TOKEN_PROGRAM_ID, ASSOCIATED_TOKEN_PROGRAM_ID
            );
            
            // --- 3. BUILD COMMON ACCOUNTS ---
            const commonAccounts = {
                user: userPublicKey,
                user_ata: tempWsolAta, // Source: Temporary WSOL ATA
                stake_mint: stakeMint,
                token_program: TOKEN_PROGRAM_ID,
                system_program: SystemProgram.programId,
                rent: SYSVAR_RENT_PUBKEY,
                associated_token_program: ASSOCIATED_TOKEN_PROGRAM_ID,
                risk_free_program: riskFreeProgramID, 
                risky_one_program: riskyOneProgramID,
                risk_free_goal: riskFreeGoalPDA,
                risky_one_goal: riskyOneGoalPDA,
                risk_free_pda_ata: riskFreePdaAta,
                risky_one_pda_ata: riskyOnePdaAta,
            };

            // --- 4. EXECUTE ROUTER CPI ---
            // @ts-ignore
            const initialProgram = new Program(initialProgramIdl, initialProgramID, provider);
            
            const instructionArgs = {
                risk_tier: riskTier === "RiskFree" ?  "RiskFree" : "HighRisk",
                stake_amount: stakeAmountBN,
                goal_duration_days: goalDurationDays,
            };

            const goalInstruction = await initialProgram.methods
                .routeCreateGoal(instructionArgs.risk_tier, instructionArgs.stake_amount, instructionArgs.goal_duration_days)
                .accounts(commonAccounts)
                .instruction(); 

            // Combine all preparation instructions and the final goal instruction
            const transaction = new Transaction();
            transaction.add(...prepInstructions, goalInstruction);

            const tx = await provider.sendAndConfirm(transaction, []);

            console.log("Transaction successful:", tx);
            setIsGoalCreated(true);
            alert(`Goal created successfully! Transaction: ${tx}`);
            
        } catch (error) {
            console.error("Goal creation failed:", error);
            alert("Goal creation failed. Check console for details.");
        } finally {
            setIsLoading(false);
        }
    };

    // --- RENDER ---
    return (
        <div style={{ padding: '20px', fontFamily: 'Arial' }}>
            <h1>Dual-Tier Staking DApp</h1>
            
            
            {connected && (
                <div>
                    <p>Connected: <strong>{publicKey?.toBase58()}</strong></p>
                    
                    <h2 style={{ marginTop: '20px' }}>Create Goal (7 Days, 1M Lamports ≈ 0.001 SOL)</h2>
                    <div style={{ display: 'flex', gap: '10px' }}>
                        <button 
                            onClick={() => createGoal("RiskFree", 1_000_000, 1)}
                            style={{ padding: '10px', background: 'lightgreen' }}
                            disabled={isLoading}
                        >
                            Create RiskFree Goal
                        </button>
                        <button 
                            onClick={() => createGoal("HighRisk", 1_000_000, 1)}
                            // onClick={() => createGoal("HighRisk", 1_000_000, 7)}
                            style={{ padding: '10px', background: 'salmon' }}
                            disabled={isLoading}
                        >
                            Create HighRisk Goal
                        </button>
                    </div>

                    {isLoading && (
                        <p style={{ color: 'orange', marginTop: '10px' }}>Processing your transaction...</p>
                    )}

                    {isGoalCreated && <p style={{ color: 'green', marginTop: '10px' }}>Goal has been created successfully!</p>}
                </div>
            )}
        </div>
    );
};

export default Hero;