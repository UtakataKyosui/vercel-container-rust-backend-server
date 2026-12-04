import { Link } from '@inertiajs/react';

import { buttonVariants } from '@/components/ui/button';

export function GoogleLoginLink() {
    return (
        <Link href="/auth/google/redirect" className={buttonVariants({ size: 'lg', variant: 'outline' })}>
            Google で続ける
        </Link>
    );
}
