import { ConnectionProvider, useWallet, WalletProvider } from '@solana/wallet-adapter-react';

import {
    WalletModalProvider,
    WalletDisconnectButton,
    WalletMultiButton
} from '@solana/wallet-adapter-react-ui';
import { clusterApiUrl } from '@solana/web3.js';

const ALCHEMY_DEVNET_URL = "https://solana-devnet.g.alchemy.com/v2/-GeuHKpzTMY2A6N9p7Exgf117eYi9MTC";


// Default styles that can be overridden by your app
import '@solana/wallet-adapter-react-ui/styles.css';
import Hero from './components/hero';
function App() {
  
  
  return<div>
  <ConnectionProvider endpoint={ALCHEMY_DEVNET_URL}>
            <WalletProvider wallets={[]} autoConnect>
                <WalletModalProvider>
                    <WalletMultiButton />
                    <WalletDisconnectButton />
                    <Hero></Hero>
                </WalletModalProvider>
            </WalletProvider>
  </ConnectionProvider>
  </div>
}

export default App