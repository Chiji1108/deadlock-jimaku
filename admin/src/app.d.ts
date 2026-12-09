declare global {
  namespace App {
    interface Locals {
      /** Cloudflare Access を通った人のメールアドレス */
      email: string;
    }
  }
}

export {};
