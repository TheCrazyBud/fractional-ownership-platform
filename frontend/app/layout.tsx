import type { Metadata } from "next";
import { Inter } from "next/font/google";
import "./globals.css";
import Navigation from "@/components/Navigation";
import Footer from "@/components/Footer";
import { WalletProvider } from "@/components/WalletProvider";
import WalletStatus from "@/components/wallet/WalletStatus";

const inter = Inter({
  subsets: ["latin"],
  variable: "--font-inter",
});

export const metadata: Metadata = {
  title: "Co-Ownership Marketplace - Fractional Asset Ownership",
  description: "Invest in fractional ownership of real-world and digital assets through blockchain technology",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en">
      <body className={`${inter.variable} font-sans antialiased flex flex-col min-h-screen`}>
        <WalletProvider>
          <Navigation />
          <main className="flex-1">
            {children}
          </main>
          <Footer />
          <WalletStatus />
        </WalletProvider>
      </body>
    </html>
  );
}
