import { Button, Card, Heading, Text } from '@fluxui-dev/react';
import { Head } from '@inertiajs/react';

export default function LoggedOut() {
    return (
        <>
            <Head title="Logged out" />

            <div className="flex min-h-screen items-center justify-center p-6">
                <Card className="w-full max-w-md space-y-6 text-center">
                    <Heading size="xl" level={1}>
                        You are logged out
                    </Heading>
                    <Text>You can close this window, or log in again.</Text>
                    <Button href="/login" className="w-full">
                        Log in again
                    </Button>
                </Card>
            </div>
        </>
    );
}
